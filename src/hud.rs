//! Screen-space HUD: top bar with both rosters, the hero console (portrait, stats,
//! abilities, inventory, commands), the shop, the death recap with buyback, the
//! scoreboard and the pause / match report. Layout is in the 1440 x 900 UI space.
use super::*;
mod field;
mod icons;
mod juice;
mod spells;
pub use juice::Juice;
pub use spells::spell_fx;
use spells::*;

/// Build the HUD's textures (fog, minimap, icon atlas) behind the loading card.
pub fn preload() {
    field::preload();
    icons::preload();
}

// ---------------------------------------------------------------- layout

/// A Watchlight's colour (its planting ring).
pub const WARD_C: Color = Color::new(0.98, 0.84, 0.45, 1.);

/// The Gloamwell's colour (river shrine, its Favor).
pub const SHRINE_C: Color = Color::new(0.59, 0.93, 0.84, 1.);
/// Tharvok's river teal, the Tide Ember's flame and the Deep Pearl's sheen.
pub const BOSS_C: Color = Color::new(0.38, 0.77, 0.78, 1.);
pub const TIDE_C: Color = Color::new(1.0, 0.69, 0.36, 1.);
pub const PEARL_C: Color = Color::new(0.78, 0.9, 1.0, 1.);

/// The Gloamwell's two lines as Dawn sees it: what is happening (claiming, contested,
/// or how to claim it), and the Favor it gives.
pub fn shrine_lines(g: &Game) -> (String, String) {
    let sh = &g.inner.shrine;
    let at = g.shrine_target();
    let seen = g.sees(0, at);
    let inside = |t: usize| {
        (0..10).any(|j| {
            g.units[j].team == t
                && g.units[j].hp > 0.
                && g.units[j].pos.distance(at) <= sim::SHRINE_RADIUS
                && !g.hidden(j, 0)
        })
    };
    let need = sim::SHRINE_CLAIM;
    let theirs = if seen { sh.claim[1] } else { 0. };
    let state = if sh.active && inside(0) && inside(1) {
        "Contested  •  claim frozen".to_string()
    } else if sh.claim[0] > 0. && sh.claim[0] >= theirs {
        format!("Dawn claiming  {:.1} of {need:.0} s", sh.claim[0].min(need))
    } else if theirs > 0. {
        format!("Dusk claiming  {:.1} of {need:.0} s", theirs.min(need))
    } else {
        format!("Gloamwell  •  stand inside {need:.0} s, no enemy hero near")
    };
    let reward = format!(
        "Favor: +{:.0}% spell damage  •  +{:.0} speed  •  {:.0} s",
        sim::FAVOR_DAMAGE * 100.,
        sim::FAVOR_SPEED,
        sim::FAVOR_TIME
    );
    (state, reward)
}

/// The console along the bottom of the screen.
const CONSOLE: Rect = Rect::new(236., 764., 1188., 130.);
/// Shop panel columns: upgrades on the left, the armory on the right.
const SHOP_X: [f32; 2] = [640., 1032.];
const SHOP_TOP: f32 = 66.;
const ROW_H: f32 = 66.;
const ROW_W: f32 = 384.;

/// Width of one active-item cell: three share the width of both columns.
const ACTIVE_W: f32 = (ROW_W * 2. + 8. - 16.) / 3.;

/// Shop section and row of `SHOP[i]`: upgrades with a recipe in column 0, base
/// items (and any outright buys the sim adds) in column 1, and the active items
/// (Z X C) side by side in a band under both, section 2.
fn shop_cell(i: usize) -> (usize, usize) {
    if let Some(slot) = sim::active_slot(i) {
        (2, slot)
    } else if Game::recipe(i).is_some() {
        (0, (0..i).filter(|&k| Game::recipe(k).is_some()).count())
    } else {
        (1, (0..i).filter(|&k| Game::recipe(k).is_none() && sim::active_slot(k).is_none()).count())
    }
}

/// Rows in the two columns.
fn shop_rows() -> usize {
    (0..SHOP.len()).filter(|&i| shop_cell(i).0 < 2).map(|i| shop_cell(i).1 + 1).max().unwrap_or(6)
}

/// Top of the active-item band.
fn actives_top() -> f32 {
    SHOP_TOP + 62. + shop_rows() as f32 * ROW_H + 30.
}

/// The open shop's panel.
pub fn store() -> Rect {
    let actives = if sim::ACTIVE_ITEMS.is_empty() { 0. } else { 30. + ROW_H };
    Rect::new(SHOP_X[0] - 8., SHOP_TOP, ROW_W * 2. + 24., 70. + shop_rows() as f32 * ROW_H + actives + 40.)
}

/// Shop row `i` (`sim::SHOP` order: six base items, six upgrades, three actives).
pub fn row(i: usize) -> Rect {
    match shop_cell(i) {
        (2, slot) => Rect::new(SHOP_X[0] + slot as f32 * (ACTIVE_W + 8.), actives_top(), ACTIVE_W, ROW_H - 6.),
        (col, r) => Rect::new(SHOP_X[col], SHOP_TOP + 62. + r as f32 * ROW_H, ROW_W, ROW_H - 6.),
    }
}

/// Ability box for slot `i` (Q W E R).
pub fn ability(i: usize) -> Rect {
    Rect::new(612. + 92. * i as f32, 778., 80., 80.)
}

/// "+" learn badge on the top right of ability box `i`; clicking it spends a point.
pub fn learn_badge(i: usize) -> Rect {
    let r = ability(i);
    Rect::new(r.right() - 22., r.y - 12., 26., 26.)
}

/// Inventory slot `k` (0..6), three by two.
fn slot(k: usize) -> Rect {
    Rect::new(990. + (k % 3) as f32 * 60., 778. + (k / 3) as f32 * 48., 56., 44.)
}

/// Gold and the shop toggle.
pub fn bag() -> Rect {
    BAG
}

/// Command buttons: stop, hold position, walk home.
fn command(k: usize) -> Rect {
    Rect::new(1180. + k as f32 * 80., 830., 76., 54.)
}

/// Roster tile `k` of `team` in the top bar.
fn tile(team: usize, k: usize) -> Rect {
    let x = if team == 0 { 292. + k as f32 * 56. } else { 868. + k as f32 * 56. };
    Rect::new(x, 6., 52., 44.)
}

/// The death recap: left of the shop when it is open, else centred.
fn recap(shop: bool, h: f32) -> Rect {
    if shop {
        Rect::new(40., 150., 520., h)
    } else {
        Rect::new(464., 210., 512., h)
    }
}

fn clock(t: f32) -> String {
    format!("{:02}:{:02}", t as i32 / 60, t as i32 % 60)
}

/// The inventory as slots: each held copy takes one, in `SHOP` order, except that
/// Watchlights stack in one slot.
fn inventory(u: &Unit) -> Vec<usize> {
    u.items
        .iter()
        .enumerate()
        .flat_map(|(k, &n)| std::iter::repeat_n(k, if k == sim::WATCHLIGHT { n.min(1) } else { n }))
        .take(sim::MAX_ITEMS)
        .collect()
}

/// Hero units of `team`, in unit order.
fn roster(g: &Game, team: usize) -> Vec<usize> {
    (0..10).filter(|&i| g.units[i].team == team).collect()
}

/// A darkening clock sweep over `r`, `left` of the way round (cooldowns).
fn sweep(r: Rect, left: f32, c: Color) {
    if left <= 0. {
        return;
    }
    let p = r.center();
    let rad = r.w.max(r.h);
    let n = 40;
    let start = -std::f32::consts::FRAC_PI_2;
    let span = std::f32::consts::TAU * left.min(1.);
    // fan of thin wedges, clipped to the box
    let clip = |q: Vec2| q.clamp(r.point(), r.point() + r.size());
    for k in 0..n {
        let a0 = start + span * k as f32 / n as f32;
        let a1 = start + span * (k + 1) as f32 / n as f32;
        let q0 = clip(p + Vec2::from_angle(a0) * rad);
        let q1 = clip(p + Vec2::from_angle(a1) * rad);
        draw_triangle(p, q0, q1, c);
    }
}

/// Gold coin glyph.
fn coin(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r, color_u8!(150, 108, 40, 255));
    draw_circle(p.x - r * 0.08, p.y - r * 0.08, r * 0.8, GOLD);
    draw_circle_lines(p.x, p.y, r * 0.55, 1.5, color_u8!(150, 108, 40, 255));
}

/// Hero portrait cropped from the forge atlas, in a team-coloured frame.
fn bust_frame(h: usize, r: Rect, c: Color, dim: bool) {
    draw_rectangle(r.x - 2., r.y - 2., r.w + 4., r.h + 4., c);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_hex(0x101c26));
    if !sprites::bust(h, r) {
        portrait(h, r.center(), r.w / 104.);
    }
    if dim {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.02, 0.03, 0.05, 0.72));
    }
}

/// One owner per press, in reverse draw order. The minimap owns its ground
/// orders even though it also blocks picking units in the world behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Scores,
    Recap,
    Shop,
    Hud,
    Minimap,
    World,
}

impl Match {
    pub fn pointer_layer(&self, m: Vec2, scores: bool) -> Layer {
        if scores {
            Layer::Scores
        } else if self.recap_rect().is_some_and(|r| r.contains(m)) {
            Layer::Recap
        } else if self.shop && store().contains(m) {
            Layer::Shop
        } else if m.y < 58. || PAUSE.contains(m) || CONSOLE.contains(m)
            || (!self.follow && FOLLOW.contains(m))
            || (0..4).any(|i| learn_badge(i).contains(m) && self.g.can_learn(0, i))
        {
            Layer::Hud
        } else if MAP.contains(m) {
            Layer::Minimap
        } else {
            Layer::World
        }
    }

    pub fn on_hud(&self, m: Vec2) -> bool {
        self.pointer_layer(m, is_key_down(KeyCode::Tab)) != Layer::World
    }

    pub fn issue_order(&mut self, pick: Option<usize>, target: Vec2, attack: bool) {
        self.selected = pick.map(|i| self.g.units[i].id);
        let mut p = target;
        if let Some(i) = pick {
            let u = &self.g.units[i];
            if u.team != 0 && self.g.invulnerable(i) {
                self.toast(if u.kind == Kind::Core {
                    "Protected    •    Destroy one inner tower first"
                } else {
                    "Protected    •    Break this lane’s outer tower first"
                });
                return;
            }
            if u.team != 0 || self.g.deniable(0, i) {
                p = u.pos;
            }
        }
        self.mark = p;
        self.g.order(p.clamp(Vec2::ZERO, Vec2::splat(SIZE)), attack);
    }

    /// The death recap's panel and buyback button (None while alive).
    fn recap_rect(&self) -> Option<Rect> {
        if self.g.units[0].hp > 0. || self.g.winner.is_some() {
            return None;
        }
        let n = self.recap_sources().len().min(4);
        let r = recap(self.shop, 153. + n as f32 * 29.);
        Some(Rect::new(r.x, r.y, r.w, r.h + 50.))
    }

    fn buyback_button(&self) -> Option<Rect> {
        self.recap_rect().map(|r| Rect::new(r.x + 60., r.bottom() - 40., r.w - 120., 38.))
    }

    fn recap_sources(&self) -> Vec<(&'static str, f32)> {
        let mut sources: Vec<(&str, f32)> = vec![];
        for hit in &self.g.inner.hits {
            if let Some(entry) = sources.iter_mut().find(|e| e.0 == hit.source) {
                entry.1 += hit.amount;
            } else {
                sources.push((hit.source, hit.amount));
            }
        }
        sources.sort_by(|a, b| b.1.total_cmp(&a.1));
        sources
    }

    /// Shop hotkeys use the same transaction as a click on a visible row.
    pub fn trade(&mut self, i: usize, sell: bool, sound: impl Fn(&'static str)) {
        if sell {
            if self.g.sell(i) {
                sound("buy");
                self.toast(&format!("Sold {} for {} gold", SHOP[i].0, Game::sell_value(i)));
            } else {
                self.toast(if self.g.can_shop(0) { "Nothing to sell" } else { "Return to base to sell" });
            }
        } else if self.g.buy(i) {
            sound("buy");
            self.toast(SHOP[i].0);
        } else {
            let need = self.g.price(0, i).0;
            self.toast(&if !self.g.can_shop(0) {
                "Return to base to shop    •    Press H to walk home".to_string()
            } else if i == sim::WATCHLIGHT && self.g.ward_stock(0) == 0 {
                format!("No Watchlights in stock    •    One more in {:.0} s", self.g.ward_restock_in(0))
            } else if i == sim::WATCHLIGHT && self.g.units[0].items[i] >= sim::WARD_CARRY {
                format!("You carry the most Watchlights ({})", sim::WARD_CARRY)
            } else if sim::active_slot(i).is_some() && self.g.units[0].items[i] > 0 {
                format!("You already carry the {}", SHOP[i].0)
            } else if self.g.units[0].gold >= need {
                "All six slots are full    •    Right-click an item to sell".to_string()
            } else {
                format!("Not enough gold    •    {need} needed")
            });
        }
    }

    /// The caller supplies the view the player clicked, before the camera pans.
    /// A single press can issue at most one order, including over the minimap.
    pub fn pointer_press(
        &mut self,
        layer: Layer,
        m: Vec2,
        right: bool,
        sound: impl Fn(&'static str),
        order: impl FnOnce(&mut Self, Option<usize>, Vec2),
    ) {
        let left = !right;
        match layer {
            Layer::Scores => return,
            Layer::Recap => {
                if left && self.buyback_button().is_some_and(|b| b.contains(m)) {
                    if self.g.buyback() {
                        sound("buy");
                        self.toast("Bought back");
                    } else if self.g.buyback_cooldown(0) > 0. {
                        self.toast("Buyback is cooling down");
                    } else {
                        self.toast(&format!("Buyback needs {} gold", self.g.buyback_cost(0)));
                    }
                }
                return;
            }
            Layer::Shop => {
                if let Some(i) = (0..SHOP.len()).find(|&i| row(i).contains(m)) {
                    self.trade(i, right, sound);
                }
                return;
            }
            Layer::Minimap => {
                if right {
                    order(self, None, self.pointer_target(layer, m));
                }
                return;
            }
            Layer::World => {
                let target = self.pointer_target(layer, m);
                let pick = self.pick(&self.plates(), m);
                order(self, pick, target);
                return;
            }
            Layer::Hud => {}
        }
        if left && BAG.contains(m) {
            self.shop = !self.shop;
            return;
        }
        if right {
            for (k, item) in inventory(&self.g.units[0]).into_iter().enumerate() {
                if slot(k).contains(m) {
                    self.trade(item, true, sound);
                    return;
                }
            }
        }
        if left {
            for k in 0..3 {
                if command(k).contains(m) {
                    sound("ui_click");
                    match k {
                        0 => self.g.stop(),
                        1 => self.g.hold(),
                        _ => {
                            self.g.walk_home();
                            self.toast("Returning to base");
                        }
                    }
                    return;
                }
            }
            for team in 0..2 {
                for (k, i) in roster(&self.g, team).into_iter().enumerate() {
                    let u = &self.g.units[i];
                    if tile(team, k).contains(m) && u.hp > 0. && !self.g.hidden(i, 0) {
                        self.cam = u.pos;
                        self.follow = i == 0;
                        return;
                    }
                }
            }
        }
    }

    pub fn hud(&self, ui: &Ui, a: &sound::Audio) {
        let g = &self.g;
        if self.ending > 0. {
            self.top_bar(ui);
            self.screen_fx(ui);
            return;
        }
        self.minimap();
        self.top_bar(ui);
        if a.muted() {
            ui.text("Muted   [M]", 22., 84., 18., LIGHT);
        }
        if g.inner.practice {
            ui.text("Practice", 22., if a.muted() { 106. } else { 84. }, 18., GOLD);
        }
        if !self.follow {
            ui.button(FOLLOW, "Space   Follow hero", false);
        }
        self.shrine_meter(ui);
        self.console(ui);
        if self.shop {
            self.store(ui);
        }
        self.recap(ui);
        self.alerts(ui);
        self.screen_fx(ui);
    }

    fn top_bar(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let ex = &g.inner.ex[0];
        panel(Rect::new(14., 12., 268., 40.), INK, SOFT.with_alpha(0.4));
        ui.mid(
            &format!(
                "{} / {} / {}    •    {} / {} LH / DN",
                u.kills, u.deaths, ex.assists, u.cs, ex.denies
            ),
            148.,
            39.,
            17.,
            LIGHT,
        );
        // score and clock
        panel(Rect::new(578., 0., 284., 58.), INK, GOLD);
        ui.mid(&g.score[0].to_string(), 626., 40., 32., TEAM[0]);
        ui.mid(&clock(g.time), 720., 34., 26., LIGHT);
        ui.mid("Dawn  ·  Dusk", 720., 51., 12., SOFT);
        ui.mid(&g.score[1].to_string(), 814., 40., 32., TEAM[1]);
        for team in 0..2 {
            for (k, i) in roster(g, team).into_iter().enumerate() {
                let v = &g.units[i];
                let r = tile(team, k);
                let Some(h) = g.hero_of(i) else { continue };
                let dead = v.hp <= 0.;
                let frame = if i == 0 { GOLD } else { TEAM[team] };
                bust_frame(h, r, frame.with_alpha(if dead { 0.5 } else { 1. }), dead);
                if dead {
                    ui.mid(&format!("{:.0}", v.respawn.ceil()), r.center().x, r.y + 30., 22., LIGHT);
                }
                // allies show health; enemies only whether they are alive
                let bar_r = Rect::new(r.x, r.bottom() + 2., r.w, 4.);
                if team == 0 && !dead {
                    bar(bar_r, v.hp / v.max_hp, TEAM[0]);
                } else {
                    draw_rectangle(bar_r.x, bar_r.y, bar_r.w, bar_r.h, if dead { INK } else { TEAM[team].with_alpha(0.75) });
                }
                if !dead {
                    let lv = vec2(r.right() - 8., r.y + 8.);
                    draw_circle(lv.x, lv.y, 8., INK);
                    ui.mid(&v.level.to_string(), lv.x, lv.y + 4.5, 12., LIGHT);
                }
            }
        }
        ui.button(PAUSE, "II   Esc", false);
    }

    fn console(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let m = ui.mouse;
        let hero = self.hero;
        let it = Game::item_stats(&u.items);
        let ex = &g.inner.ex[0];
        panel(CONSOLE, INK, GOLD);
        // portrait and level
        let pr = Rect::new(248., 776., 100., 100.);
        bust_frame(hero, pr, ACC[hero], u.hp <= 0.);
        let lv = vec2(pr.right() - 4., pr.bottom() - 4.);
        draw_circle(lv.x, lv.y, 16., INK);
        draw_circle_lines(lv.x, lv.y, 16., 2., GOLD);
        ui.mid(&u.level.to_string(), lv.x, lv.y + 7., 20., LIGHT);
        if u.hp <= 0. {
            ui.mid(&format!("{:.0}", u.respawn.ceil()), pr.center().x, pr.center().y + 12., 34., LIGHT);
        }
        // name, bars, stats
        ui.title(HEROES[hero], 360. + 52., 798., 24., LIGHT);
        ui.text(&sim::ROLES[hero].to_uppercase(), 476., 797., 12., ACC[hero]);
        for (k, (v, max, c, h)) in [
            (u.hp, u.max_hp, Color::from_hex(0x2c9a62), 20.),
            (u.mana, u.max_mana, Color::from_hex(0x3769c9), 14.),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 806. + k as f32 * 25.;
            bar(Rect::new(360., y, 236., h), v / max.max(1.), c);
            ui.mid(&format!("{:.0} / {:.0}", v.max(0.), max), 478., y + h * 0.5 + 6., if k == 0 { 16. } else { 13. }, WHITE);
        }
        bar(Rect::new(360., 848., 236., 4.), g.xp(0) / Game::xp_needed(u.level), GOLD);
        let attack_speed = if ex.haste > 0. { 1. + ex.haste_as } else { 1. };
        let lifesteal = it.lifesteal + if ex.frenzy > 0. { ex.lifesteal } else { 0. };
        let stats = [
            ("DMG", format!("{:.0}", g.attack_damage(0))),
            ("AS", format!("{:.0}%", attack_speed * 100.)),
            ("MS", format!("{:.0}", g.speed(0))),
            ("RNG", format!("{:.0}", u.range)),
            ("AP", format!("{:.0}", it.power)),
            ("CDR", format!("{:.0}%", it.cooldown.min(0.4) * 100.)),
            ("LS", format!("{:.0}%", lifesteal * 100.)),
            ("ARM", format!("{:.0}", if ex.armor_t > 0. { ex.armor } else { 0. })),
        ];
        for (k, (label, value)) in stats.iter().enumerate() {
            let x = 360. + (k % 4) as f32 * 60.;
            let y = 870. + (k / 4) as f32 * 17.;
            ui.text(label, x, y, 10., SOFT);
            ui.mid(value, x + 42., y, 13., LIGHT);
        }
        // abilities
        let cdr = 1. - it.cooldown.min(0.4);
        let mut tooltip = None;
        for (i, (name, desc, cost, cd)) in SPELLS[hero].iter().enumerate() {
            let r = ability(i);
            let rank = g.rank(0, i);
            let learnable = g.can_learn(0, i);
            let ready = u.cd[i] <= 0. && rank > 0 && u.mana >= *cost;
            let dim = if rank == 0 { 0.32 } else if ready { 1. } else { 0.62 };
            icons::ability(hero, i, r, dim);
            sweep(r, u.cd[i] / (cd * cdr).max(0.1), Color::new(0.01, 0.02, 0.04, 0.62));
            let edge = if ready { ACC[hero] } else { SOFT.with_alpha(0.5) };
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., edge);
            draw_rectangle(r.x + 2., r.y + 2., 18., 18., INK.with_alpha(0.8));
            ui.mid(["Q", "W", "E", "R"][i], r.x + 11., r.y + 16., 14., if ready { LIGHT } else { SOFT });
            let mana_short = rank > 0 && u.mana < *cost;
            ui.text(&format!("{cost:.0}"), r.right() - 26., r.bottom() - 5., 13., if mana_short { TEAM[1] } else { SKYBLUE });
            if rank > 0 && u.cd[i] > 0. {
                let t = if u.cd[i] < 10. { format!("{:.1}", u.cd[i]) } else { format!("{:.0}", u.cd[i]) };
                ui.mid(&t, r.center().x + 1., r.center().y + 11., 26., BLACK);
                ui.mid(&t, r.center().x, r.center().y + 10., 26., LIGHT);
            } else if rank == 0 && !learnable {
                let need = Game::rank_level(i, 0);
                if u.level < need {
                    ui.mid(&format!("Lv {need}"), r.center().x, r.center().y + 8., 18., SOFT);
                }
            }
            // rank pips
            let max = sim::MAX_RANK[i];
            for k in 0..max {
                let px = r.center().x + (k as f32 - (max as f32 - 1.) / 2.) * 16.;
                let pip = Rect::new(px - 6., r.bottom() + 4., 12., 4.);
                if k < rank {
                    draw_rectangle(pip.x, pip.y, pip.w, pip.h, ACC[hero]);
                } else {
                    draw_rectangle(pip.x, pip.y, pip.w, pip.h, Color::from_hex(0x22313c));
                }
            }
            ui.fit(name, r.center().x, r.bottom() + 22., 12., if rank > 0 { LIGHT } else { SOFT }, 88.);
            if learnable {
                let b = learn_badge(i);
                let pulse = 0.75 + 0.25 * (g.time * 5.).sin();
                panel(b, GOLD.with_alpha(pulse), LIGHT);
                ui.mid("+", b.center().x, b.y + 21., 26., INK);
            }
            if r.contains(m) {
                tooltip = Some((i, *name, *desc, *cost, cd * cdr, rank, max));
            }
        }
        // inventory
        let items = inventory(u);
        let mut item_tip = None;
        for k in 0..sim::MAX_ITEMS {
            let r = slot(k);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::from_hex(0x0d1820));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, SOFT.with_alpha(0.25));
            if let Some(&item) = items.get(k) {
                let slot = sim::active_slot(item);
                let left = slot.map_or(0., |s| g.item_cooldown(0, s));
                icons::item(item, r, if left > 0. { 0.6 } else { 1. });
                if let Some(s) = slot {
                    // active: its key, and the recharge as a clock sweep with seconds
                    let full = sim::ITEM_COOLDOWN.get(s).copied().unwrap_or(1.);
                    sweep(r, left / full.max(0.1), Color::new(0.01, 0.02, 0.04, 0.62));
                    if left > 0. {
                        let t = format!("{:.0}", left.ceil());
                        ui.mid(&t, r.center().x + 1., r.center().y + 8., 20., BLACK);
                        ui.mid(&t, r.center().x, r.center().y + 7., 20., LIGHT);
                    }
                    draw_rectangle(r.x + 1., r.y + 1., 14., 14., INK.with_alpha(0.85));
                    let c = if left > 0. { SOFT } else { icons::item_color(item) };
                    ui.mid(["Z", "X", "C"][s], r.x + 8., r.y + 12., 12., c);
                }
                if item == sim::WATCHLIGHT {
                    // the stack: planted with V
                    draw_rectangle(r.x + 1., r.y + 1., 14., 14., INK.with_alpha(0.85));
                    ui.mid("T", r.x + 8., r.y + 12., 12., WARD_C);
                    let n = format!("×{}", u.items[item]);
                    ui.text(&n, r.right() - 21., r.bottom() - 3., 15., BLACK);
                    ui.text(&n, r.right() - 22., r.bottom() - 4., 15., LIGHT);
                }
                if r.contains(m) {
                    item_tip = Some(item);
                }
            }
        }
        // gold, shop, commands
        let b = bag();
        let hot = b.contains(m);
        panel(b, if hot { Color::from_hex(0x1c2e3a) } else { INK }, GOLD.with_alpha(0.8));
        coin(vec2(b.x + 22., b.center().y), 11.);
        ui.text(&u.gold.to_string(), b.x + 40., b.center().y + 9., 24., GOLD);
        ui.mid(if self.shop { "Close  B" } else { "Shop  B" }, b.right() - 50., b.center().y + 7., 17., LIGHT);
        let order = ex.order;
        for (k, (key, label)) in [("S", "Stop"), ("D", "Hold"), ("H", "Home")].iter().enumerate() {
            let r = command(k);
            let active = match k {
                1 => order == sim::Order::HoldPosition,
                2 => matches!(order, sim::Order::Move(p) if p == sim::fountain(0)),
                _ => false,
            };
            let hot = r.contains(m);
            panel(
                r,
                if active {
                    Color::from_hex(0x2a3b2c)
                } else if hot {
                    Color::from_hex(0x1c2e3a)
                } else {
                    Color::from_hex(0x101c26)
                },
                if active { GOLD } else { SOFT.with_alpha(0.45) },
            );
            ui.mid(key, r.center().x, r.y + 24., 20., if active { GOLD } else { LIGHT });
            ui.mid(label, r.center().x, r.y + 44., 13., SOFT);
        }
        self.status_chips(ui);
        if let Some((i, name, desc, cost, cd, rank, max)) = tooltip {
            let r = Rect::new(470., 628., 700., 128.);
            panel(r, INK, GOLD);
            icons::ability(hero, i, Rect::new(r.x + 12., r.y + 12., 52., 52.), 1.);
            ui.title(name, r.x + 76. + 140., r.y + 34., 22., GOLD);
            ui.text(&format!("Rank {rank} of {max}"), r.x + 76., r.y + 58., 15., SOFT);
            ui.text(&format!("{cost:.0} mana"), r.right() - 250., r.y + 58., 15., SKYBLUE);
            ui.text(&format!("{cd:.1}s cooldown"), r.right() - 150., r.y + 58., 15., LIGHT);
            ui.fit(desc, r.center().x, r.y + 96., 16., LIGHT, r.w - 28.);
            let key = ["Q", "W", "E", "R"][i];
            let favor = g.inner.shrine.favor[u.team];
            if favor > 0. && eclipse_lanes::kit::ability(hero, i).stats.iter().any(|s| s.probe.favored()) {
                ui.mid(
                    &format!("Gloamwell's Favor: this spell's damage +{:.0}% for {:.0} s", sim::FAVOR_DAMAGE * 100., favor.ceil()),
                    r.center().x,
                    r.y + 118.,
                    13.,
                    SHRINE_C,
                );
            } else {
                ui.mid(&format!("{key} cast    •    Ctrl + {key} learn"), r.center().x, r.y + 118., 13., SOFT);
            }
        } else if let Some(item) = item_tip {
            // actives carry a long use line, so their tooltip is wider
            let w = if sim::active_slot(item).is_some() { 620. } else { 400. };
            let r = Rect::new(1180. - w, 680., w, 78.);
            panel(r, INK, GOLD);
            icons::item(item, Rect::new(r.x + 10., r.y + 10., 44., 44.), 1.);
            ui.text(SHOP[item].0, r.x + 66., r.y + 28., 18., GOLD);
            if let Some(s) = sim::active_slot(item) {
                let key = ["Z", "X", "C"][s];
                ui.text(&format!("{key} to use"), r.right() - 90., r.y + 28., 15., icons::item_color(item));
            }
            ui.fit(SHOP[item].1, r.x + 66. + (w - 80.) / 2., r.y + 50., 14., LIGHT, w - 80.);
            ui.text(
                &format!("Right-click at the fountain to sell for {} gold", Game::sell_value(item)),
                r.x + 66.,
                r.y + 70.,
                12.,
                SOFT,
            );
        }
    }

    fn store(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let m = ui.mouse;
        let shop = g.can_shop(0);
        let p = store();
        panel(p, INK, GOLD);
        for (col, title) in ["Upgrades", "Armory"].into_iter().enumerate() {
            let x = SHOP_X[col];
            ui.title(title, x + 70., SHOP_TOP + 40., 30., GOLD);
            ui.text(if col == 0 { "Shift + 1 – 6" } else { "1 – 6" }, x + 150., SHOP_TOP + 38., 15., SOFT);
        }
        ui.text(
            if shop { "Right-click sells" } else { "Return to your fountain to buy" },
            SHOP_X[1] + 214.,
            SHOP_TOP + 38.,
            15.,
            if shop { SOFT } else { TEAM[1] },
        );
        if let Some(&first) = sim::ACTIVE_ITEMS.first() {
            let y = row(first).y - 10.;
            ui.title("Actives", SHOP_X[0] + 52., y, 24., GOLD);
            ui.text("Z  X  C  to use    •    one of each    •    click to buy", SHOP_X[0] + 116., y - 1., 14., SOFT);
        }
        let owned = u.items;
        let mut active_tip = None;
        for i in 0..SHOP.len() {
            let r = row(i);
            let (name, desc, _) = SHOP[i];
            let (cost, _) = g.price(0, i);
            let can = g.can_buy(0, i);
            let hot = r.contains(m);
            if let Some(slot) = sim::active_slot(i) {
                self.active_cell(ui, i, slot, r, hot, can);
                if hot {
                    active_tip = Some(desc);
                }
                continue;
            }
            panel(
                r,
                if hot { Color::from_hex(0x1f3341) } else { Color::from_hex(0x0f1b25) },
                if can { GOLD.with_alpha(if hot { 1. } else { 0.55 }) } else { SOFT.with_alpha(0.25) },
            );
            let icon = Rect::new(r.x + 8., r.y + 8., 44., 44.);
            icons::item(i, icon, if can || owned[i] > 0 { 1. } else { 0.55 });
            let (col, k) = shop_cell(i);
            if k < 6 {
                draw_rectangle(icon.x, icon.y, 14., 14., INK.with_alpha(0.85));
                ui.mid(&(k + 1).to_string(), icon.x + 7., icon.y + 12., 12., if col == 0 { GOLD } else { LIGHT });
            }
            if owned[i] > 0 {
                ui.text(&format!("×{}", owned[i]), icon.right() - 18., icon.bottom() - 2., 13., LIGHT);
            }
            ui.text(name, r.x + 62., r.y + 22., 17., if can { LIGHT } else { SOFT });
            ui.text(&format!("{cost} g"), r.right() - 64., r.y + 22., 16., if u.gold >= cost { GOLD } else { SOFT });
            if i == sim::WATCHLIGHT {
                // short use line, the team's stock and its next restock, the carry limit
                let line = format!(
                    "T plants within {:.0}: sees {:.0} round for {:.0} min",
                    sim::WARD_RANGE,
                    eclipse_lanes::vision::WARD_SIGHT,
                    sim::WARD_LIFE / 60.
                );
                ui.text(&line, r.x + 62., r.y + 39., 12., SOFT);
                let stock = g.ward_stock(0);
                let line = if stock < sim::WARD_STOCK.1 {
                    format!("Team stock {stock} / {}  •  next in {:.0} s", sim::WARD_STOCK.1, g.ward_restock_in(0))
                } else {
                    format!("Team stock {stock} / {}", sim::WARD_STOCK.1)
                };
                ui.text(&line, r.x + 62., r.y + 55., 12., if stock > 0 { GOLD.with_alpha(0.85) } else { TEAM[1] });
                ui.text(&format!("carry {}", sim::WARD_CARRY), r.right() - 58., r.y + 55., 12., SOFT);
            } else {
                // the stat line, without the recipe the row draws itself
                let stat = desc.split("  (").next().unwrap_or(desc);
                ui.text(stat, r.x + 62., r.y + 39., 12., SOFT);
            }
            if let Some((parts, gold)) = Game::recipe(i) {
                let mut have = owned;
                for (j, c) in parts.iter().enumerate() {
                    let got = have[*c] > 0;
                    if got {
                        have[*c] -= 1;
                    }
                    let q = Rect::new(r.x + 62. + j as f32 * 26., r.y + 44., 18., 18.);
                    icons::item(*c, q, if got { 1. } else { 0.45 });
                    let pip = vec2(q.right(), q.y);
                    draw_circle(pip.x, pip.y, 4.5, INK);
                    draw_circle(pip.x, pip.y, 3.2, if got { TEAM[0] } else { TEAM[1] });
                }
                ui.text(&format!("+ {gold} g recipe"), r.x + 62. + 56., r.y + 58., 12., GOLD.with_alpha(0.8));
            }
        }
        let foot = Rect::new(p.x + 12., p.bottom() - 34., p.w - 24., 26.);
        if let Some(desc) = active_tip {
            // an active's full use line, in place of the slot count
            ui.fit(desc, foot.center().x, foot.y + 18., 14., LIGHT, foot.w);
        } else {
            ui.mid(
                &format!(
                    "{} of {} slots used    •    Selling refunds half    •    Upgrades use the parts you hold",
                    g.held(0),
                    sim::MAX_ITEMS
                ),
                foot.center().x,
                foot.y + 18.,
                14.,
                SOFT,
            );
        }
    }

    /// One active item in the shop's band: icon with its key, name, stats,
    /// price (or "Owned") and cooldown.
    fn active_cell(&self, ui: &Ui, i: usize, slot: usize, r: Rect, hot: bool, can: bool) {
        let g = &self.g;
        let u = &g.units[0];
        let (name, desc, _) = SHOP[i];
        let (cost, _) = g.price(0, i);
        let have = u.items[i] > 0;
        let col = icons::item_color(i);
        panel(
            r,
            if hot { Color::from_hex(0x1f3341) } else { Color::from_hex(0x0f1b25) },
            if have {
                col.with_alpha(0.7)
            } else if can {
                GOLD.with_alpha(if hot { 1. } else { 0.55 })
            } else {
                SOFT.with_alpha(0.25)
            },
        );
        let icon = Rect::new(r.x + 8., r.y + 8., 44., 44.);
        icons::item(i, icon, if can || have { 1. } else { 0.55 });
        draw_rectangle(icon.x, icon.y, 15., 15., INK.with_alpha(0.85));
        ui.mid(["Z", "X", "C"][slot], icon.x + 7.5, icon.y + 12., 12., col);
        ui.text(name, r.x + 60., r.y + 20., 15., if can || have { LIGHT } else { SOFT });
        let stat = desc.split(". Use:").next().unwrap_or(desc);
        ui.text(stat, r.x + 60., r.y + 36., 11., SOFT);
        if have {
            ui.text("Owned", r.x + 60., r.y + 53., 13., col);
        } else {
            ui.text(&format!("{cost} g"), r.x + 60., r.y + 53., 13., if u.gold >= cost { GOLD } else { SOFT });
        }
        let cd = sim::ITEM_COOLDOWN.get(slot).copied().unwrap_or(0.);
        ui.text(&format!("{cd:.0} s cooldown"), r.right() - 92., r.y + 53., 12., SOFT);
    }

    fn recap(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let Some(full) = self.recap_rect() else { return };
        let sources = self.recap_sources();
        let r = Rect::new(full.x, full.y, full.w, full.h - 50.);
        let cx = r.center().x;
        panel(r, INK, GOLD);
        let last = g.inner.hits.last().map_or("Unknown", |h| h.source);
        ui.title(&format!("Respawning in {:.0}s", u.respawn.ceil()), cx, r.y + 40., 28., GOLD);
        ui.mid(&format!("Final hit: {last}    •    Last 8 seconds"), cx, r.y + 73., 17., LIGHT);
        for (i, (name, dmg)) in sources.iter().take(4).enumerate() {
            let y = r.y + 109. + i as f32 * 29.;
            ui.text(name, r.x + 26., y, 17., LIGHT);
            bar(Rect::new(r.x + 190., y - 12., 208., 9.), dmg / sources[0].1, TEAM[1]);
            ui.mid(&format!("{dmg:.0}"), r.right() - 58., y, 17., LIGHT);
        }
        ui.fit(
            match last {
                "Tower" | "Core" => "Let creeps draw fire before you move in.",
                "Fountain" => "Stay out of the inner ring at the enemy fountain.",
                "Melee creeps" | "Ranged creeps" => "Wait for your wave before crossing the river.",
                _ => "Use E to escape, then H to walk home and heal.",
            },
            cx,
            r.bottom() - 18.,
            16.,
            SOFT,
            r.w - 30.,
        );
        let b = self.buyback_button().unwrap();
        let cost = g.buyback_cost(0);
        let wait = g.buyback_cooldown(0);
        let ready = g.can_buyback(0);
        let hot = ready && b.contains(ui.mouse);
        panel(
            b,
            if hot {
                GOLD
            } else if ready {
                Color::from_hex(0x2a2414)
            } else {
                INK
            },
            if ready { GOLD } else { SOFT.with_alpha(0.5) },
        );
        ui.mid(
            &if wait > 0. {
                format!("Buyback ready in {:.0}s", wait.ceil())
            } else if ready {
                format!("Buy back now   •   Y or click   •   {cost} gold")
            } else {
                format!("Buyback costs {cost} gold    •    you have {}", u.gold)
            },
            b.center().x,
            b.y + 25.,
            17.,
            if hot {
                INK
            } else if ready {
                GOLD
            } else {
                SOFT
            },
        );
    }

    /// The Gloamwell while it stands, over its ring in the world: the claim building
    /// (ours, and the enemy's while we see the ring) as arcs, what is happening, and
    /// what it gives (the Godot client's overlay `_shrine_meter`).
    fn shrine_meter(&self, ui: &Ui) {
        let g = &self.g;
        let sh = &g.inner.shrine;
        if !sh.active {
            return;
        }
        let p = vec2(720., 450.) + (g.shrine_target() - self.cam) / self.zoom - vec2(0., 70. / self.zoom);
        if p.x < -80. || p.x > 1520. || p.y < 130. || p.y > 700. {
            return;
        }
        draw_circle(p.x, p.y, 21., INK.with_alpha(0.85));
        arc(p, 17., 0., std::f32::consts::TAU, 3., SHRINE_C.with_alpha(0.35));
        for (t, frac) in self.shrine_claims() {
            arc(p, 17. - 4. * t as f32, -1.571, std::f32::consts::TAU * frac.min(1.), 3.5, TEAM[t]);
        }
        let (state, reward) = shrine_lines(g);
        ui.mid(&state, p.x, p.y + 40., 15., SHRINE_C);
        ui.mid(&reward, p.x, p.y + 57., 13., LIGHT);
    }

    fn alerts(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        if u.hp <= 0. {
            return;
        }
        let fountain = u.pos.distance(sim::fountain(1)) <= sim::FOUNTAIN_BURN_RADIUS;
        let lock = g.structure_lock();
        if fountain || lock.is_some() || u.hp / u.max_hp < 0.3 {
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
            panel(Rect::new(495., 690., 450., 44.), INK, TEAM[1]);
            ui.mid(warning, 720., 719., 20., LIGHT);
            draw_rectangle_lines(0., 0., 1440., 900., 14., TEAM[1].with_alpha(0.38 + 0.16 * (g.time * 6.).sin()));
        } else if self.until > g.time || g.time < 12. {
            // Under the top bar, clear of plates; under the shop while it is open.
            let r = if self.shop {
                let s = store();
                Rect::new(s.center().x - 300., s.bottom() + 10., 600., 38.)
            } else {
                Rect::new(420., if self.follow { 62. } else { 122. }, 600., 38.)
            };
            panel(r, INK.with_alpha(0.86), SOFT);
            ui.fit(
                if self.until > g.time {
                    &self.msg
                } else {
                    "Wait for your wave    •    Stay behind it    •    H to walk home"
                },
                r.center().x,
                r.y + 26.,
                18.,
                LIGHT,
                584.,
            );
        }
    }

    /// Both teams: hero, level, K / D / A, LH / DN, gold and items.
    fn table(&self, ui: &Ui, top: f32) {
        let g = &self.g;
        // six item slots must fit inside the 736-wide panel
        let cols = [("Lv", 604.), ("K / D / A", 684.), ("LH / DN", 776.), ("Gold", 852.), ("Items", 975.)];
        for (s, x) in cols {
            ui.mid(s, x, top, 15., SOFT);
        }
        for team in 0..2 {
            let y0 = top + 18. + team as f32 * 262.;
            let ids = roster(g, team);
            let kills: usize = ids.iter().map(|&i| g.units[i].kills).sum();
            draw_rectangle(366., y0, 708., 26., TEAM[team].with_alpha(0.16));
            ui.text(["Dawn", "Dusk"][team], 378., y0 + 19., 17., TEAM[team]);
            ui.text(&format!("{kills} kills"), 470., y0 + 19., 14., SOFT);
            for (k, &i) in ids.iter().enumerate() {
                let u = &g.units[i];
                let ex = &g.inner.ex[i];
                let y = y0 + 30. + k as f32 * 46.;
                if i == 0 {
                    draw_rectangle(366., y, 708., 44., GOLD.with_alpha(0.08));
                }
                let Some(h) = g.hero_of(i) else { continue };
                bust_frame(h, Rect::new(372., y + 3., 38., 38.), TEAM[team], u.hp <= 0.);
                ui.text(HEROES[h], 422., y + 21., 18., if i == 0 { GOLD } else { LIGHT });
                ui.text(sim::ROLES[h], 422., y + 38., 12., SOFT);
                if u.hp <= 0. {
                    ui.text(&format!("{:.0}s", u.respawn.ceil()), 540., y + 28., 15., TEAM[1]);
                }
                ui.mid(&u.level.to_string(), 604., y + 28., 18., LIGHT);
                ui.mid(&format!("{} / {} / {}", u.kills, u.deaths, ex.assists), 684., y + 28., 18., LIGHT);
                ui.mid(&format!("{} / {}", u.cs, ex.denies), 776., y + 28., 18., LIGHT);
                ui.mid(&u.gold.to_string(), 852., y + 28., 18., GOLD);
                for (n, item) in inventory(u).into_iter().enumerate() {
                    icons::item(item, Rect::new(886. + n as f32 * 31., y + 8., 27., 27.), 1.);
                }
            }
        }
    }

    pub fn scores(&self, ui: &Ui) {
        panel(Rect::new(352., 96., 736., 640.), INK, GOLD);
        ui.title("Battle report", 720., 140., 32., GOLD);
        ui.mid(&clock(self.g.time), 720., 164., 16., SOFT);
        self.table(ui, 190.);
    }

    pub fn overlay(&self, ui: &Ui) -> usize {
        draw_rectangle(0., 0., 1440., 900., BLACK.with_alpha(0.62));
        if self.g.winner.is_some() {
            let won = self.g.winner == Some(self.g.units[0].team);
            panel(Rect::new(352., 40., 736., 820.), INK, GOLD);
            ui.title(if won { "Victory" } else { "Defeat" }, 720., 110., 58., if won { GOLD } else { TEAM[1] });
            ui.mid(
                &format!("{}   •   Dawn {}  –  {} Dusk", clock(self.g.time), self.g.score[0], self.g.score[1]),
                720.,
                146.,
                21.,
                LIGHT,
            );
            self.table(ui, 186.);
            if ui.button(Rect::new(450., 778., 256., 58.), "Rematch", true) {
                return 2;
            }
            if ui.button(Rect::new(725., 778., 265., 58.), "Choose hero", false) {
                return 3;
            }
            return 0;
        }
        panel(Rect::new(354., 112., 732., 665.), INK, GOLD);
        ui.title("Paused", 720., 196., 55., GOLD);
        for (j, (k, v)) in [
            ("Click or right-click", "Move or focus an enemy"),
            ("A   /   S   /   D", "Attack-move to cursor   /   Stop   /   Hold position"),
            ("Q W E R", "Cast toward cursor   •   Ctrl + key to learn"),
            ("B  /  H  /  Tab", "Shop  /  Walk home  /  Hold for scores"),
            ("Y", "Buy back while dead   •   Or click the recap's button"),
            ("Arrows   /   Space", "Pan camera   /   Follow hero"),
            ("Shift + drag", "Move the camera freely"),
            ("Minimap", "Click to look, right-click to move"),
            ("Scroll   /   Option", "Zoom   /   Show attack range"),
            ("M  /  F  /  Esc", "Audio  /  Fullscreen  /  Resume"),
        ]
        .iter()
        .enumerate()
        {
            let y = 246. + 31. * j as f32;
            ui.text(k, 415., y, 19., GOLD);
            ui.text(v, 632., y, 19., LIGHT);
        }
        if ui.button(Rect::new(450., 573., 540., 62.), "Resume", true) {
            return 1;
        }
        if ui.button(Rect::new(450., 660., 256., 58.), "Rematch", false) {
            return 2;
        }
        if ui.button(Rect::new(725., 660., 265., 58.), "Choose hero", false) {
            return 3;
        }
        0
    }
}
