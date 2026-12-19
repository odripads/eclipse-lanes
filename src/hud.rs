//! Screen-space HUD: top bar with both rosters, the hero console (portrait, stats,
//! abilities, inventory, commands), the shop, the death recap with buyback, the
//! scoreboard and the pause / match report. Layout is in the 1440 x 900 UI space.
use super::*;
mod buttons;
mod field;
mod icons;
mod juice;
mod paint;
mod spells;
pub use buttons::{item_key, Feedback};
use buttons::{relic_icon, UNAFFORD_C};
pub use juice::Juice;
pub use spells::spell_fx;
use spells::*;

/// Build the HUD's textures (fog, minimap, icon atlas, the painted icons and chrome)
/// behind the loading card.
pub fn preload() {
    field::preload();
    paint::preload();
    icons::preload();
}

/// Heroes with painted ability icons (the rest draw glyphs).
pub fn painted_heroes() -> Vec<&'static str> {
    paint::painted()
}

/// Ability `slot` of `hero` in `r`, framed (the hero select's kit).
pub fn spell_icon(hero: usize, slot: usize, r: Rect) {
    draw_rectangle(
        r.x - 1.,
        r.y - 1.,
        r.w + 2.,
        r.h + 2.,
        Color::new(0., 0., 0., 0.9),
    );
    icons::spell(hero, slot, r, false, WHITE);
    paint::frame(r, slot == 3, WHITE);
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
/// A ping's colour by its call: fight, push, defend or gather (the 3D client's too).
pub fn ping_colour(k: sim::PingKind) -> Color {
    match k {
        sim::PingKind::Fight => Color::new(1., 0.46, 0.33, 1.),
        sim::PingKind::Push => Color::new(0.92, 0.76, 0.49, 1.),
        sim::PingKind::Defend => Color::new(0.47, 0.77, 1., 1.),
        sim::PingKind::Gather => Color::new(0.67, 0.93, 0.86, 1.),
    }
}
/// The side and hidden shops' colours (their stalls and map marks; the 3D client's too).
pub const SIDE_SHOP_C: Color = Color::new(0.31, 0.71, 0.63, 1.);
pub const HIDDEN_SHOP_C: Color = Color::new(0.67, 0.47, 0.9, 1.);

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

/// The colour a shop site is marked in.
pub fn shop_colour(site: sim::Site) -> Color {
    if site == sim::Site::Hidden {
        HIDDEN_SHOP_C
    } else {
        SIDE_SHOP_C
    }
}

/// The console along the bottom of the screen.
const CONSOLE: Rect = Rect::new(236., 764., 1188., 130.);
/// Shop panel columns: the shelves (`sim::SHELVES`) in order, each under its
/// title, flowing down one column and on into the next.
const SHOP_X: [f32; 3] = [640., 904., 1168.];
const SHOP_TOP: f32 = 66.;
const ROW_H: f32 = 28.;
const ROW_W: f32 = 256.;
/// Rows a column holds (shelf titles included).
const SHOP_ROWS: usize = 19;
/// Rows start under the panel's title.
const ROWS_TOP: f32 = SHOP_TOP + 54.;

/// Column and row of each shelf's title, then of each `ITEMS[i]`: shelf by shelf,
/// a title then its items, a column holding SHOP_ROWS rows (a title never ends one).
fn shop_flow() -> (
    [(usize, usize); sim::SHELVES.len()],
    [(usize, usize); ITEM_KINDS],
) {
    let mut titles = [(0, 0); sim::SHELVES.len()];
    let mut cells = [(0, 0); ITEM_KINDS];
    let (mut col, mut r) = (0, 0);
    for (s, shelf) in sim::SHELVES.iter().enumerate() {
        if r + 2 > SHOP_ROWS {
            col += 1;
            r = 0;
        }
        titles[s] = (col, r);
        r += 1;
        for &k in shelf.iter() {
            if r >= SHOP_ROWS {
                col += 1;
                r = 0;
            }
            cells[k] = (col, r);
            r += 1;
        }
    }
    (titles, cells)
}

/// The open shop's panel.
pub fn store() -> Rect {
    Rect::new(
        SHOP_X[0] - 8.,
        SHOP_TOP,
        (ROW_W + 8.) * SHOP_X.len() as f32 + 8.,
        54. + SHOP_ROWS as f32 * ROW_H + 92.,
    )
}

/// The row at column `col`, row `r` of the shop.
fn shop_slot(col: usize, r: usize) -> Rect {
    Rect::new(
        SHOP_X[col.min(SHOP_X.len() - 1)],
        ROWS_TOP + r as f32 * ROW_H,
        ROW_W,
        ROW_H - 3.,
    )
}

/// Shop row of `ITEMS[i]`.
pub fn row(i: usize) -> Rect {
    let (col, r) = shop_flow().1[i];
    shop_slot(col, r)
}

/// The quick-buy line and the stash line at the foot of the shop.
fn quick_line() -> Rect {
    let p = store();
    Rect::new(p.x + 12., p.bottom() - 86., p.w - 24., 34.)
}
fn stash_line() -> Rect {
    let p = store();
    Rect::new(p.x + 12., p.bottom() - 46., p.w - 24., 34.)
}

/// Ability box for slot `i` (Q W E R); the ultimate's is a little larger, in its
/// ornate frame.
pub fn ability(i: usize) -> Rect {
    if i == 3 {
        Rect::new(612. + 92. * 3. + 2., 777., 82., 82.)
    } else {
        Rect::new(612. + 92. * i as f32, 778., 80., 80.)
    }
}

/// "+" learn badge on the top right of ability box `i`; clicking it spends a point.
pub fn learn_badge(i: usize) -> Rect {
    let r = ability(i);
    Rect::new(r.right() - 20., r.y - 16., 32., 32.)
}

/// Inventory slot `k` (0..6), three by two.
fn slot(k: usize) -> Rect {
    Rect::new(
        990. + (k % 3) as f32 * 58.,
        776. + (k / 3) as f32 * 56.,
        50.,
        50.,
    )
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
    let x = if team == 0 {
        292. + k as f32 * 56.
    } else {
        868. + k as f32 * 56.
    };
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

/// The inventory as slots 1 to 6 (`Game::item_slots`).
fn inventory(g: &Game) -> [Option<usize>; sim::MAX_ITEMS] {
    g.item_slots(0)
}

/// Hero units of `team`, in unit order.
fn roster(g: &Game, team: usize) -> Vec<usize> {
    (0..10).filter(|&i| g.units[i].team == team).collect()
}

/// A darkening clock sweep over `r` with `left` of it to go (cooldowns), drawn as a fan:
/// the dark part runs from the hand, which turns clockwise from 12 o'clock, on round to
/// 12 o'clock, as the baked mask has it (paint.rs `sweep`, which draws it when embedded).
fn sweep(r: Rect, left: f32, c: Color) {
    if left <= 0. {
        return;
    }
    let p = r.center();
    let rad = r.w.max(r.h);
    let n = 40;
    let span = std::f32::consts::TAU * left.min(1.);
    let start = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU - span;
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

/// The Tide Ember's icon on the face of the hero who holds it (top bar, console
/// portrait, scoreboard: which hero holds it is public), glowing, in square `r`.
fn ember_mark(r: Rect) {
    paint::glow(r, TIDE_C.with_alpha(0.4), 1.15);
    relic_icon(r, 0, 1.);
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
        // with the shop open Tab is the goal modifier (Tab + click), not the scores
        if scores && !self.shop {
            Layer::Scores
        } else if self.recap_rect().is_some_and(|r| r.contains(m)) {
            Layer::Recap
        } else if self.shop && store().contains(m) {
            Layer::Shop
        } else if m.y < 58.
            || PAUSE.contains(m)
            || CONSOLE.contains(m)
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

    /// Painted relics stay visible above the terrain, with a single nearest hover label.
    pub fn ground_relics(&self, ui: &Ui, mouse: Vec2) {
        let g = &self.g;
        if g.inner.drops.is_empty() {
            return;
        }
        let team = g.units[0].team;
        let hover = if self.on_hud(ui.mouse) {
            None
        } else {
            g.drop_at(team, mouse)
        };
        for d in g.visible_drops(team) {
            let col = if d.item == sim::TIDE_EMBER {
                TIDE_C
            } else {
                PEARL_C
            };
            let hot = hover.is_some_and(|h| h.id == d.id);
            let p = d.pos;
            let size = if hot { 42. } else { 36. };
            let rect = Rect::new(p.x - size * 0.5, p.y - size * 0.5, size, size);
            paint::glow(rect, col.with_alpha(0.65), 1.4);
            draw_circle_lines(p.x, p.y, size * 0.72, 3., if hot { WHITE } else { col });
            relic_icon(rect, d.item, 1.);
        }
        if let Some(d) = hover {
            let label = format!(
                "{}    •    {}",
                sim::DROP_NAMES[d.item],
                clock((d.fade - g.time).ceil())
            );
            let p = d.pos - vec2(0., 55. * self.zoom);
            let sz = vec2(200., 32.) * self.zoom;
            panel(
                Rect::new(p.x - sz.x * 0.5, p.y - sz.y * 0.5, sz.x, sz.y),
                INK,
                GOLD,
            );
            ui.mid(&label, p.x, p.y + 6. * self.zoom, 17. * self.zoom, LIGHT);
        }
    }

    pub fn on_hud(&self, m: Vec2) -> bool {
        self.pointer_layer(m, is_key_down(KeyCode::Tab)) != Layer::World
    }

    /// Order the player's hero to `target` (or unit `pick`); false when refused.
    pub fn issue_order(&mut self, pick: Option<usize>, target: Vec2, attack: bool) -> bool {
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
                return false;
            }
            if u.team != 0 || self.g.deniable(0, i) {
                p = u.pos;
            }
        }
        self.mark = p;
        let p = p.clamp(Vec2::ZERO, Vec2::splat(SIZE));
        if pick.is_some() {
            self.g.order(p, attack);
        } else {
            self.g.order_ground(p, attack);
        }
        true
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
        if self.g.ember_reviving(0) {
            return None;
        }
        self.recap_rect()
            .map(|r| Rect::new(r.x + 60., r.bottom() - 40., r.w - 120., 38.))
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
            if !Game::sellable(i) {
                sound("error");
                self.toast(&format!("The {} can't be sold", SHOP[i].0));
            } else if self.g.sell(i) {
                sound("buy");
                self.toast(&format!(
                    "Sold {} for {} gold",
                    SHOP[i].0,
                    Game::sell_value(i)
                ));
            } else {
                self.toast(if self.g.shops_in_reach(0) != 0 {
                    "Nothing to sell"
                } else {
                    "Sell at a shop"
                });
            }
        } else if self.g.buy(i) {
            sound("buy_item");
            let stashed = self.g.purse(0).stash[i] > 0 && self.g.shops_in_reach(0) == 0;
            self.toast(&if stashed {
                format!("{}    •    In the stash: C sends the courier", SHOP[i].0)
            } else {
                SHOP[i].0.to_string()
            });
        } else {
            let need = self.g.price(0, i);
            self.toast(&match self.g.price_now(0, i) {
                None if i == sim::WATCHLIGHT && self.g.ward_stock(0) == 0 => {
                    format!(
                        "No Watchlights in stock    •    One more in {:.0} s",
                        self.g.ward_restock_in(0)
                    )
                }
                None if i == sim::WATCHLIGHT && self.g.owned(0, i) >= sim::WARD_CARRY => {
                    format!(
                        "You own the most Watchlights ({})    •    Plant one with its slot key",
                        sim::WARD_CARRY
                    )
                }
                None if sim::shop_stock(i) == sim::AT_HIDDEN => {
                    format!("{} is sold only at the hidden shops", SHOP[i].0)
                }
                None if sim::active_slot(i).is_some() && self.g.owned(0, i) > 0 => {
                    format!("You already own the {}", SHOP[i].0)
                }
                None => {
                    "Inventory and stash are full    •    Right-click an item to sell".to_string()
                }
                Some(_) => format!("Not enough gold    •    {need} needed"),
            });
        }
    }

    /// Right-click (or Tab + click) on a completed item in the shop: make it (or
    /// stop it being) the quick-buy goal.
    pub fn toggle_goal(&mut self, i: usize, sound: impl Fn(&'static str)) {
        if Game::recipe(i).is_none() {
            return;
        }
        let goal = (self.g.purse(0).goal != Some(i)).then_some(i);
        self.g.set_goal(goal);
        sound("ui_click");
        self.toast(&match goal {
            Some(k) => format!(
                "Quick-buy: {}    •    Auto-buy buys each affordable part",
                SHOP[k].0
            ),
            None => "Quick-buy cleared".to_string(),
        });
    }

    /// N: buy the quick-buy goal's next part.
    pub fn quick_buy(&mut self, sound: impl Fn(&'static str)) {
        let Some(next) = self.g.quick_buy_next(0) else {
            if let sim::QuickBuy::Waiting(k) = self.g.quick_buy_state(0) {
                self.toast(&format!(
                    "{} is paid    •    C brings its parts together",
                    SHOP[k].0
                ));
            } else {
                self.toast("No quick-buy goal    •    Right-click an item in the shop");
            }
            return;
        };
        self.trade(next, false, sound);
    }

    /// C (Shift+C): send the courier out with the stash (call it home).
    pub fn courier(&mut self, home: bool, sound: impl Fn(&'static str)) {
        if home {
            self.g.courier_return();
            sound("ui_click");
            self.toast("Courier returning");
        } else {
            match self.g.courier_delivery() {
                sim::Delivery::Queued | sim::Delivery::AlreadyQueued => {
                    sound("ui_click");
                    let c = self.g.courier(0);
                    if !self.g.alive(c.unit) {
                        let back = (c.back_at - self.g.time).max(0.).ceil();
                        self.toast(&format!("The courier was slain    •    It brings your stash when it is back in {back} s"));
                    } else {
                        self.toast("Courier on its way with your stash");
                    }
                }
                sim::Delivery::NoSpace => {
                    sound("error");
                    self.toast(
                        "No room for the stash items    •    Sell or combine something first",
                    );
                }
                sim::Delivery::Empty => {
                    sound("error");
                    self.toast("Your stash is empty");
                }
                sim::Delivery::Unavailable => {
                    sound("error");
                    self.toast("The courier waits until you respawn");
                }
            }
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
                    // Tab + click sets the quick-buy goal, as a right-click does; a
                    // click with Tab down never buys or sells
                    if (right || self.tab) && Game::recipe(i).is_some() {
                        self.toggle_goal(i, sound);
                    } else if !self.tab {
                        self.trade(i, right, sound);
                    }
                } else if quick_line().contains(m) {
                    if right
                        && (is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift))
                    {
                        self.g.set_goal(None);
                        self.toast("Quick-buy cleared");
                    } else {
                        self.quick_buy(sound);
                    }
                } else if stash_line().contains(m) {
                    self.courier(right, sound);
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
            if self.shop {
                sound("ui_shop_open");
            }
            return;
        }
        if right {
            for (k, item) in inventory(&self.g).into_iter().enumerate() {
                if let Some(item) = item.filter(|_| slot(k).contains(m)) {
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
            ui.text(
                "Practice",
                22.,
                if a.muted() { 106. } else { 84. },
                18.,
                GOLD,
            );
        }
        // hidden while F1 holds the camera on the hero too
        if !self.follow && !self.hero_key {
            ui.button(FOLLOW, "Follow hero   F1", false);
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
                    ui.mid(
                        &format!("{:.0}", v.respawn.ceil()),
                        r.center().x,
                        r.y + 30.,
                        22.,
                        LIGHT,
                    );
                }
                // allies show health; enemies only whether they are alive
                let bar_r = Rect::new(r.x, r.bottom() + 2., r.w, 4.);
                if team == 0 && !dead {
                    bar(bar_r, v.hp / v.max_hp, TEAM[0]);
                } else {
                    draw_rectangle(
                        bar_r.x,
                        bar_r.y,
                        bar_r.w,
                        bar_r.h,
                        if dead {
                            INK
                        } else {
                            TEAM[team].with_alpha(0.75)
                        },
                    );
                }
                if !dead {
                    let lv = vec2(r.right() - 8., r.y + 8.);
                    draw_circle(lv.x, lv.y, 8., INK);
                    ui.mid(&v.level.to_string(), lv.x, lv.y + 4.5, 12., LIGHT);
                }
                if g.inner.ex[i].ember > g.time {
                    ember_mark(Rect::new(r.x + 2., r.bottom() - 16., 14., 14.));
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
            ui.mid(
                &format!("{:.0}", u.respawn.ceil()),
                pr.center().x,
                pr.center().y + 12.,
                34.,
                LIGHT,
            );
        }
        if ex.ember > g.time {
            ember_mark(Rect::new(pr.right() - 27., pr.y + 5., 22., 22.));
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
            ui.mid(
                &format!("{:.0} / {:.0}", v.max(0.), max),
                478.,
                y + h * 0.5 + 6.,
                if k == 0 { 16. } else { 13. },
                WHITE,
            );
        }
        bar(
            Rect::new(360., 848., 236., 4.),
            g.xp(0) / Game::xp_needed(u.level),
            GOLD,
        );
        let attack_speed = if ex.haste > 0. { 1. + ex.haste_as } else { 1. };
        let lifesteal = it.lifesteal
            + if ex.frenzy > 0. { ex.lifesteal } else { 0. }
            + if ex.blood { sim::BLOOD_MOON.1 } else { 0. };
        let stats = [
            ("DMG", format!("{:.0}", g.attack_damage(0))),
            ("AS", format!("{:.0}%", attack_speed * 100.)),
            ("MS", format!("{:.0}", g.speed(0))),
            ("RNG", format!("{:.0}", u.range)),
            ("AP", format!("{:.0}", it.power)),
            ("CDR", format!("{:.0}%", it.cooldown.min(0.4) * 100.)),
            ("LS", format!("{:.0}%", lifesteal * 100.)),
            (
                "ARM",
                format!("{:.0}", if ex.armor_t > 0. { ex.armor } else { 0. }),
            ),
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
        for i in 0..4 {
            self.ability_button(ui, i, cdr);
            if ability(i).contains(m) {
                tooltip = Some(i);
            }
        }
        // inventory
        let items = inventory(g);
        let mut item_tip = None;
        for k in 0..sim::MAX_ITEMS {
            if let Some(item) = items[k] {
                self.item_slot(ui, k, item);
                if slot(k).contains(m) {
                    item_tip = Some((k, item));
                }
            } else {
                self.empty_slot(k);
            }
        }
        // gold, shop, commands
        let b = bag();
        let hot = b.contains(m);
        panel(
            b,
            if hot { Color::from_hex(0x1c2e3a) } else { INK },
            GOLD.with_alpha(0.8),
        );
        coin(vec2(b.x + 22., b.center().y), 11.);
        ui.text(&u.gold.to_string(), b.x + 40., b.center().y + 9., 24., GOLD);
        ui.mid(
            if self.shop { "Close  B" } else { "Shop  B" },
            b.right() - 50.,
            b.center().y + 7.,
            17.,
            LIGHT,
        );
        let order = ex.order;
        for (k, (key, label)) in [("S", "Stop"), ("D", "Hold"), ("H", "Home")]
            .iter()
            .enumerate()
        {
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
            ui.mid(
                key,
                r.center().x,
                r.y + 24.,
                20.,
                if active { GOLD } else { LIGHT },
            );
            ui.mid(label, r.center().x, r.y + 44., 13., SOFT);
        }
        let relic_tip = self.relic_chips(ui);
        let prompt = self.skill_prompt(ui);
        let status_tip = self.status_icons(ui, (prompt - 10.).min(ability(3).right()));
        self.channel_bar(ui);
        if let Some(i) = tooltip {
            self.spell_tip(ui, i);
        } else if let Some((slot, item)) = item_tip {
            self.item_tip(ui, item, slot);
        } else if let Some((k, v, r)) = status_tip {
            self.status_tip(ui, k, v, r);
        } else if let Some((k, r)) = relic_tip {
            self.relic_tip(ui, k, r);
        }
    }

    fn store(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let m = ui.mouse;
        let reach = g.shops_in_reach(0);
        let p = store();
        panel(p, INK, GOLD);
        let bx = SHOP_X[0];
        ui.title("Armory", bx + 60., SHOP_TOP + 38., 26., GOLD);
        ui.text(
            "click buys    •    right-click: quick-buy goal",
            bx + 128.,
            SHOP_TOP + 36.,
            13.,
            SOFT,
        );
        let place = if reach & sim::AT_BASE != 0 {
            "at your fountain"
        } else if reach & sim::AT_HIDDEN != 0 {
            "at a hidden shop"
        } else if reach & sim::AT_SIDE != 0 {
            "at a side shop"
        } else {
            "away: buys go to the stash"
        };
        ui.text(
            place,
            SHOP_X[2] + 100.,
            SHOP_TOP + 36.,
            13.,
            if reach != 0 { SOFT } else { TEAM[1] },
        );
        for (s, &(col, r)) in shop_flow().0.iter().enumerate() {
            let t = shop_slot(col, r);
            ui.heading(sim::SHELF_NAMES[s], t.x + 4., t.y + 20., 17., GOLD);
        }
        let owned: [usize; ITEM_KINDS] = std::array::from_fn(|k| g.owned(0, k));
        let goal = g.purse(0).goal;
        let mut tip = None;
        for i in 0..SHOP.len() {
            let r = row(i);
            let (name, desc, full) = SHOP[i];
            let now = g.price_now(0, i);
            let can = g.can_buy(0, i);
            let hot = r.contains(m);
            if hot {
                tip = Some(desc);
            }
            panel(
                r,
                if hot {
                    Color::from_hex(0x1f3341)
                } else {
                    Color::from_hex(0x0f1b25)
                },
                if goal == Some(i) {
                    TEAM[0]
                } else if can {
                    GOLD.with_alpha(if hot { 1. } else { 0.5 })
                } else {
                    SOFT.with_alpha(0.2)
                },
            );
            let icon = Rect::new(r.x + 3., r.y + 2., 21., 21.);
            icons::item(i, icon, if can || owned[i] > 0 { 1. } else { 0.5 });
            paint::bevel(
                icon,
                icons::tier_color(i).with_alpha(if can || owned[i] > 0 { 1. } else { 0.6 }),
            );
            ui.text(
                name,
                r.x + 30.,
                r.y + 17.,
                13.,
                if can { LIGHT } else { SOFT },
            );
            if owned[i] > 0 {
                ui.text(&format!("×{}", owned[i]), r.x + 15., r.y + 23., 10., LIGHT);
            }
            // the Watchlight: the team's stock and its next restock
            if i == sim::WATCHLIGHT {
                let stock = g.ward_stock(0);
                let line = if stock < sim::WARD_STOCK.1 {
                    format!(
                        "stock {stock}/{} · {:.0}s",
                        sim::WARD_STOCK.1,
                        g.ward_restock_in(0)
                    )
                } else {
                    format!("stock {stock}/{}", sim::WARD_STOCK.1)
                };
                ui.text(
                    &line,
                    r.x + 118.,
                    r.y + 17.,
                    11.,
                    if stock > 0 {
                        GOLD.with_alpha(0.85)
                    } else {
                        TEAM[1]
                    },
                );
            }
            // parts owned (bright) or missing (dim)
            if let Some((parts, _)) = Game::recipe(i) {
                let mut have = owned;
                for (j, &c) in parts.iter().enumerate() {
                    let got = have[c] > 0;
                    if got {
                        have[c] -= 1;
                    }
                    let q = Rect::new(
                        r.right() - 46. - (parts.len() - j) as f32 * 14.,
                        r.y + 6.,
                        13.,
                        13.,
                    );
                    icons::item(c, q, if got { 1. } else { 0.35 });
                    draw_rectangle_lines(
                        q.x,
                        q.y,
                        q.w,
                        q.h,
                        1.,
                        icons::tier_color(c).with_alpha(0.7),
                    );
                    draw_circle(q.right(), q.y + 2., 3., if got { TEAM[0] } else { TEAM[1] });
                }
            }
            if sim::shop_stock(i) == sim::AT_HIDDEN && reach & sim::AT_HIDDEN == 0 {
                ui.text(
                    "hidden",
                    r.right() - 88.,
                    r.y + 17.,
                    11.,
                    Color::from_hex(0xb48cff),
                );
            }
            let cost = now.unwrap_or(full);
            ui.text(
                &format!("{cost}"),
                r.right() - 40.,
                r.y + 17.,
                13.,
                if u.gold >= cost && now.is_some() {
                    GOLD
                } else {
                    UNAFFORD_C
                },
            );
        }
        // quick-buy
        let q = quick_line();
        let hot = q.contains(m);
        panel(
            q,
            if hot {
                Color::from_hex(0x1c2e3a)
            } else {
                Color::from_hex(0x101c26)
            },
            SOFT.with_alpha(0.4),
        );
        match (goal, g.quick_buy_next(0)) {
            (Some(k), Some(next)) => {
                icons::item(k, Rect::new(q.x + 4., q.y + 4., 26., 26.), 1.);
                let what = if next == k {
                    "its recipe".to_string()
                } else {
                    SHOP[next].0.to_string()
                };
                ui.text(
                    &format!(
                        "Quick-buy  {}    •    next: {}  {} g    •    N",
                        SHOP[k].0,
                        what,
                        g.price(0, next)
                    ),
                    q.x + 40.,
                    q.y + 23.,
                    15.,
                    LIGHT,
                );
            }
            _ => ui.text(
                "Quick-buy: right-click an upgrade to build toward it; auto-buy is on",
                q.x + 12.,
                q.y + 23.,
                14.,
                SOFT,
            ),
        }
        // stash and courier
        let st = stash_line();
        let hot = st.contains(m);
        panel(
            st,
            if hot {
                Color::from_hex(0x1c2e3a)
            } else {
                Color::from_hex(0x101c26)
            },
            SOFT.with_alpha(0.4),
        );
        ui.text("Stash", st.x + 10., st.y + 23., 15., GOLD);
        let stash = g.purse(0).stash;
        let mut x = st.x + 64.;
        for k in 0..ITEM_KINDS {
            for _ in 0..if sim::stacks(k) {
                stash[k].min(1)
            } else {
                stash[k]
            } {
                icons::item(k, Rect::new(x, st.y + 4., 26., 26.), 1.);
                x += 30.;
            }
        }
        let c = g.courier(0);
        let state = if g.units[c.unit].hp <= 0. {
            format!("courier back in {:.0}s", (c.back_at - g.time).max(0.))
        } else {
            match c.errand {
                sim::Errand::Idle if c.called => "courier fetching your stash".to_string(),
                sim::Errand::Idle => "courier at the fountain".to_string(),
                sim::Errand::Deliver(_) => "courier bringing your items".to_string(),
                sim::Errand::Return => "courier returning".to_string(),
            }
        };
        ui.text(
            &format!("{state}    •    C deliver   Shift+C return"),
            st.x + 260.,
            st.y + 23.,
            14.,
            SOFT,
        );
        if let Some(desc) = tip {
            let f = Rect::new(p.x, p.bottom() + 6., p.w, 30.);
            panel(f, INK, SOFT.with_alpha(0.4));
            ui.fit(desc, f.center().x, f.y + 20., 14., LIGHT, f.w - 20.);
        }
    }

    fn recap(&self, ui: &Ui) {
        let g = &self.g;
        let u = &g.units[0];
        let Some(full) = self.recap_rect() else {
            return;
        };
        let sources = self.recap_sources();
        let r = Rect::new(full.x, full.y, full.w, full.h - 50.);
        let cx = r.center().x;
        panel(r, INK, GOLD);
        let last = g.inner.hits.last().map_or("Unknown", |h| h.source);
        ui.title(
            &format!("Respawning in {:.0}s", u.respawn.ceil()),
            cx,
            r.y + 40.,
            28.,
            GOLD,
        );
        ui.mid(
            &format!("Final hit: {last}    •    Last 8 seconds"),
            cx,
            r.y + 73.,
            17.,
            LIGHT,
        );
        for (i, (name, dmg)) in sources.iter().take(4).enumerate() {
            let y = r.y + 109. + i as f32 * 29.;
            ui.text(name, r.x + 26., y, 17., LIGHT);
            bar(
                Rect::new(r.x + 190., y - 12., 208., 9.),
                dmg / sources[0].1,
                TEAM[1],
            );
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
        let Some(b) = self.buyback_button() else {
            let msg = format!(
                "Tide Ember    •    Reviving here in {:.0}s",
                u.respawn.ceil()
            );
            ui.mid(&msg, cx, full.bottom() - 15., 19., GOLD);
            return;
        };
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
        let p = vec2(720., 450.) + (g.shrine_target() - self.cam) / self.zoom
            - vec2(0., 70. / self.zoom);
        if p.x < -80. || p.x > 1520. || p.y < 130. || p.y > 700. {
            return;
        }
        draw_circle(p.x, p.y, 21., INK.with_alpha(0.85));
        arc(
            p,
            17.,
            0.,
            std::f32::consts::TAU,
            3.,
            SHRINE_C.with_alpha(0.35),
        );
        for (t, frac) in self.shrine_claims() {
            arc(
                p,
                17. - 4. * t as f32,
                -1.571,
                std::f32::consts::TAU * frac.min(1.),
                3.5,
                TEAM[t],
            );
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
            draw_rectangle_lines(
                0.,
                0.,
                1440.,
                900.,
                14.,
                TEAM[1].with_alpha(0.38 + 0.16 * (g.time * 6.).sin()),
            );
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
        let cols = [
            ("Lv", 604.),
            ("K / D / A", 684.),
            ("LH / DN", 776.),
            ("Gold", 852.),
            ("Items", 975.),
        ];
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
                if ex.ember > g.time {
                    ember_mark(Rect::new(397., y + 1., 14., 14.));
                }
                ui.text(
                    HEROES[h],
                    422.,
                    y + 21.,
                    18.,
                    if i == 0 { GOLD } else { LIGHT },
                );
                ui.text(sim::ROLES[h], 422., y + 38., 12., SOFT);
                if u.hp <= 0. {
                    ui.text(
                        &format!("{:.0}s", u.respawn.ceil()),
                        540.,
                        y + 28.,
                        15.,
                        TEAM[1],
                    );
                }
                ui.mid(&u.level.to_string(), 604., y + 28., 18., LIGHT);
                ui.mid(
                    &format!("{} / {} / {}", u.kills, u.deaths, ex.assists),
                    684.,
                    y + 28.,
                    18.,
                    LIGHT,
                );
                ui.mid(
                    &format!("{} / {}", u.cs, ex.denies),
                    776.,
                    y + 28.,
                    18.,
                    LIGHT,
                );
                let intel = g.score_intel(i, g.units[0].team);
                let gold = intel.gold.map_or_else(|| "—".into(), |n| n.to_string());
                ui.mid(&gold, 852., y + 28., 18., GOLD);
                for (n, item) in intel.slots.into_iter().flatten().enumerate() {
                    let q = Rect::new(886. + n as f32 * 31., y + 8., 27., 27.);
                    icons::item(item, q, 1.);
                    draw_rectangle_lines(
                        q.x,
                        q.y,
                        q.w,
                        q.h,
                        1.5,
                        icons::tier_color(item).with_alpha(0.8),
                    );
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
            ui.title(
                if won { "Victory" } else { "Defeat" },
                720.,
                110.,
                58.,
                if won { GOLD } else { TEAM[1] },
            );
            ui.mid(
                &format!(
                    "{}   •   Dawn {}  –  {} Dusk",
                    clock(self.g.time),
                    self.g.score[0],
                    self.g.score[1]
                ),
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
            (
                "A   /   S   /   D",
                "Attack-move to cursor   /   Stop   /   Hold position",
            ),
            ("Q W E R", "Cast toward cursor   •   Ctrl + key to learn"),
            (
                "B  /  H  /  Tab",
                "Shop  /  Walk home  /  Scores (shop: + click sets goal)",
            ),
            (
                "Y   /   T   /   L",
                "Buy back   /   Teleport (Lodestar Scroll)   /   Taunt",
            ),
            (
                "1 – 6   /   N   /   C",
                "Use an item   /   Quick-buy   /   Courier (Shift: call home)",
            ),
            (
                "Arrows   /   F1",
                "Pan camera   /   Centre on hero (hold: follow)",
            ),
            ("Shift + drag", "Move the camera freely"),
            ("Minimap", "Click to look, right-click to move"),
            (
                "Scroll   /   Option",
                "Zoom / Range   •   Uphill from below: 25% miss",
            ),
            ("M  /  F  /  Esc", "Audio  /  Fullscreen  /  Resume"),
        ]
        .iter()
        .enumerate()
        {
            let y = 246. + 29. * j as f32;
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
