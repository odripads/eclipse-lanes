//! The console's buttons, effect icons and tooltips, in the same 2015 style as the Godot
//! client's HUD: painted ability icons in bevelled gold frames (the ultimate's ornate and
//! larger) with a clockwise cooldown sweep and its seconds, a ready flash and ring pulse,
//! a desaturated blue look and a pulsing mana badge while the hero is short of mana, a
//! red flash and shake on a refused cast, a press dip, a hover lift and glow, gold rank
//! pips and a bouncing gold "+"; item slots framed in their tier's colour, actives with
//! their own sweep and passives with a slow sheen; effects as icons with their elapsed
//! time; Tharvok's relics over the gold, led by their icons in the relic tier; tooltips
//! led by the icon, the name in the display font and a mana, cooldown and range row, with
//! numbers coloured by what they do. `Feedback` eases the flashes.
use super::*;
use eclipse_lanes::kit::{self, Aim, Measure};

const FAIL_C: Color = color_u8!(236, 70, 58, 255);
const MANA_C: Color = color_u8!(110, 170, 255, 255);
/// A price the hero can't pay yet.
pub(super) const UNAFFORD_C: Color = color_u8!(232, 92, 80, 255);
const DMG_C: Color = color_u8!(255, 132, 92, 255);
const HEAL_C: Color = color_u8!(120, 226, 128, 255);
const SHIELD_C: Color = color_u8!(140, 200, 255, 255);
const AP_C: Color = color_u8!(178, 152, 255, 255);
const ATK_C: Color = color_u8!(255, 178, 98, 255);
/// The next rank's numbers.
const BUFFED: Color = color_u8!(130, 230, 120, 255);
const GOLD_DEEP: Color = color_u8!(176, 132, 62, 255);
const KEYS: [&str; 4] = ["Q", "W", "E", "R"];
const ITEM_KEYS: [&str; 6] = ["1", "2", "3", "4", "5", "6"];

pub fn item_key(k: usize, slot: usize) -> &'static str {
    if k == sim::LODESTAR {
        "T"
    } else {
        ITEM_KEYS.get(slot).copied().unwrap_or("")
    }
}
/// Rank pips and ability names under the buttons.
const PIP_Y: f32 = 867.;
const NAME_Y: f32 = 885.;
/// The effect row over the console.
const STATUS_Y: f32 = 722.;
const STATUS_SIZE: f32 = 32.;
const STATUS_STEP: f32 = 37.;
/// `icons::STATUS` rows whose number is not a time.
const SHIELD: usize = 6;
const SLOW: usize = 3;
const ARMOR: usize = 8;
/// Whetted Edge's row: its value is the notch count, not a duration.
const EDGE: usize = 16;
/// The relics' rows: the Tide Ember (seconds before it fades), a Deep Pearl's heal.
const EMBER: usize = 19;
const PEARL: usize = 20;
/// One tracked effect per `icons::STATUS` row.
const N_STATUS: usize = icons::STATUS.len();
/// A relic chip's text starts here, right of its icon.
const RELIC_TEXT_X: f32 = 36.;

/// Each effect on the player, in `icons::STATUS` order: seconds left (a shield: its
/// strength), 0 when absent.
pub(super) fn status_values(g: &Game) -> [f32; N_STATUS] {
    let ex = &g.inner.ex[0];
    let team = g.units[0].team;
    let favor = g.inner.shrine.favor;
    [
        ex.stun,
        ex.silence,
        ex.root,
        if ex.rage <= 0. { ex.slow } else { 0. },
        ex.dot,
        ex.mark,
        ex.shield,
        ex.haste,
        ex.armor_t,
        ex.invis,
        ex.venom,
        ex.frenzy,
        ex.rage,
        ex.spin,
        ex.frail,
        ex.cleave,
        ex.edge,
        favor[team],
        favor[1 - team],
        (ex.ember - g.time).max(0.),
        ex.pearl_t.max(0.),
        if ex.blood { 1. } else { 0. },
        ex.block_t,
        ex.mirror,
        ex.hex,
        ex.ravage,
        ex.briar,
        if ex.banner { 1. } else { 0. },
        ex.taunt_sec,
        ex.grave,
    ]
}

/// Where a relic chip's icon sits: square at its left, inset to leave its rim room.
fn relic_icon_rect(chip: Rect) -> Rect {
    let side = chip.h - 8.;
    Rect::new(chip.x + 5., chip.y + 4., side, side)
}

/// A relic's icon on the HUD: black backing, the relic, a thin rim in the relic tier.
pub(super) fn relic_icon(r: Rect, k: usize, dim: f32) {
    draw_rectangle(
        r.x - 1.5,
        r.y - 1.5,
        r.w + 3.,
        r.h + 3.,
        Color::new(0., 0., 0., 0.9),
    );
    icons::relic(k, r, dim);
    draw_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        1.,
        icons::TIER_COLS[icons::Tier::Relic as usize].with_alpha(0.9),
    );
}

/// Button feedback the sim doesn't keep, eased in wall-clock time: ready flashes when a
/// cooldown ends (or a rank is learned), refused casts and uses, presses, hover lifts,
/// and the strength each effect started at (its sweep's full turn).
#[derive(Default)]
pub struct Feedback {
    ready: [f32; 4],
    fail: [f32; 4],
    press: [f32; 4],
    lift: [f32; 4],
    was: [f32; 4],
    item_ready: [f32; sim::ACTIVES],
    item_fail: [f32; sim::ACTIVES],
    item_press: [f32; sim::ACTIVES],
    item_was: [f32; sim::ACTIVES],
    slot_lift: [f32; 6],
    status_prev: [f32; N_STATUS],
    status_max: [f32; N_STATUS],
}

fn ease(v: f32, to: f32, step: f32) -> f32 {
    if v < to {
        (v + step).min(to)
    } else {
        (v - step).max(to)
    }
}

impl Feedback {
    /// Ability `slot` was cast.
    pub fn press(&mut self, slot: usize) {
        if let Some(v) = self.press.get_mut(slot) {
            *v = 1.;
        }
    }
    /// Ability `slot` was refused.
    pub fn fail(&mut self, slot: usize) {
        if let Some(v) = self.fail.get_mut(slot) {
            *v = 1.;
        }
    }
    /// Ability `slot` gained a rank: the same flash as coming off cooldown.
    pub fn learned(&mut self, slot: usize) {
        if let Some(v) = self.ready.get_mut(slot) {
            *v = 1.;
        }
    }
    /// Active item `slot` (`ACTIVE_ITEMS` order) was used.
    pub fn press_item(&mut self, slot: usize) {
        if let Some(v) = self.item_press.get_mut(slot) {
            *v = 1.;
        }
    }
    /// Active item `slot` was refused.
    pub fn fail_item(&mut self, slot: usize) {
        if let Some(v) = self.item_fail.get_mut(slot) {
            *v = 1.;
        }
    }

    /// Jump every eased value to where it is heading (smoke captures of a still sim).
    pub fn settle(&mut self, g: &Game, mouse: Vec2) {
        self.update(1., g, mouse);
    }

    /// Move every flash `dt` seconds on, catch cooldowns that just ended, follow the
    /// pointer's hover and note effects that started or were refreshed.
    pub fn update(&mut self, dt: f32, g: &Game, mouse: Vec2) {
        let u = &g.units[0];
        for i in 0..4 {
            let cd = u.cd[i];
            if self.was[i] > 0. && cd <= 0. && g.rank(0, i) > 0 {
                self.ready[i] = 1.;
            }
            self.was[i] = cd;
            self.ready[i] = (self.ready[i] - dt * 1.8).max(0.);
            self.fail[i] = (self.fail[i] - dt * 2.4).max(0.);
            self.press[i] = (self.press[i] - dt * 6.).max(0.);
            let hot = if ability(i).contains(mouse) { 1. } else { 0. };
            self.lift[i] = ease(self.lift[i], hot, dt * 9.);
        }
        for s in 0..sim::ACTIVES {
            let cd = g.item_cooldown(0, s);
            if self.item_was[s] > 0. && cd <= 0. {
                self.item_ready[s] = 1.;
            }
            self.item_was[s] = cd;
            self.item_ready[s] = (self.item_ready[s] - dt * 1.8).max(0.);
            self.item_fail[s] = (self.item_fail[s] - dt * 2.4).max(0.);
            self.item_press[s] = (self.item_press[s] - dt * 6.).max(0.);
        }
        let slots = inventory(g);
        for k in 0..6 {
            let hot = if slots[k].is_some() && slot(k).contains(mouse) {
                1.
            } else {
                0.
            };
            self.slot_lift[k] = ease(self.slot_lift[k], hot, dt * 9.);
        }
        let v = status_values(g);
        for k in 0..v.len() {
            // a fresh or refreshed effect starts its sweep over
            if v[k] <= 0. {
                self.status_max[k] = 0.;
            } else if v[k] > self.status_prev[k] + 0.05 || self.status_max[k] < v[k] {
                self.status_max[k] = v[k];
            }
            self.status_prev[k] = v[k];
        }
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Centred text with a dark outline, in the display font when `display`.
pub(super) fn outlined(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color, display: bool) {
    let draw = |x: f32, y: f32, c: Color| {
        if display {
            ui.title(s, x, y, size, c)
        } else {
            ui.mid(s, x, y, size, c)
        }
    };
    let k = (size / 14.).clamp(1., 2.);
    for o in [
        vec2(-k, 0.),
        vec2(k, 0.),
        vec2(0., -k),
        vec2(0., k),
        vec2(k * 0.8, k * 1.2),
    ] {
        draw(x + o.x, y + o.y, Color::new(0., 0., 0., 0.85 * c.a));
    }
    draw(x, y, c);
}

/// The cooldown sweep (`left` of it to go) from the baked mask, else as a fan.
pub(super) fn sweep_over(r: Rect, left: f32, c: Color) {
    if !paint::sweep(r, left, c, false) {
        sweep(r, left, c);
    }
}

/// A small mark before a tooltip number: "mana" a drop, "cooldown" a clock, "range" a
/// target.
fn mark(kind: &str, c: Vec2, s: f32, col: Color) {
    match kind {
        "mana" => {
            draw_circle(c.x, c.y + s * 0.18, s * 0.52, col);
            draw_triangle(
                vec2(c.x, c.y - s * 0.85),
                vec2(c.x - s * 0.47, c.y),
                vec2(c.x + s * 0.47, c.y),
                col,
            );
            draw_circle(
                c.x - s * 0.18,
                c.y + s * 0.05,
                s * 0.14,
                Color::new(1., 1., 1., 0.6),
            );
        }
        "cooldown" => {
            draw_circle_lines(c.x, c.y, s * 0.7, s * 0.2, col);
            draw_line(c.x, c.y, c.x, c.y - s * 0.45, s * 0.18, col);
            draw_line(c.x, c.y, c.x + s * 0.35, c.y + s * 0.1, s * 0.18, col);
        }
        _ => {
            draw_circle_lines(c.x, c.y, s * 0.72, s * 0.16, col);
            draw_circle_lines(c.x, c.y, s * 0.38, s * 0.16, col);
            draw_circle(c.x, c.y, s * 0.13, col);
        }
    }
}

/// A tooltip number's colour, by what its label says it does.
fn stat_color(label: &str) -> Color {
    let l = label.to_lowercase();
    if ["damage", "burn", "poison", "thorns", "strike"]
        .iter()
        .any(|w| l.contains(w))
    {
        DMG_C
    } else if l.starts_with("heal") || l.contains("lifesteal") {
        HEAL_C
    } else if l.starts_with("shield") {
        SHIELD_C
    } else if l.contains("stun") {
        STUN_C
    } else if l.starts_with("root") {
        ROOT_C
    } else if l.starts_with("silence") {
        SILENCE_C
    } else if l.contains("slow") {
        SLOW_C
    } else if l == "bind" {
        BLOOD_C
    } else {
        LIGHT
    }
}

fn secs(v: f32) -> String {
    if (v - v.round()).abs() < 0.005 {
        format!("{:.0} s", v)
    } else if (v * 10. - (v * 10.).round()).abs() < 0.05 {
        format!("{v:.1} s")
    } else {
        format!("{v:.2} s")
    }
}

fn tip_value(v: f32, m: Measure) -> String {
    match m {
        Measure::Seconds => secs(v),
        Measure::Percent => format!("{:.0}%", v * 100.),
        _ => format!("{:.0}", v),
    }
}

/// `s` broken into lines at most `width` wide at `size`.
fn wrap(ui: &Ui, s: &str, size: f32, width: f32) -> Vec<String> {
    let mut lines = vec![];
    let mut line = String::new();
    for word in s.split_whitespace() {
        let next = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && ui.width(&next, size) > width {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

impl Match {
    /// Ability `i`'s button, pips, name and "+" (`cdr` scales its cooldown).
    pub(super) fn ability_button(&self, ui: &Ui, i: usize, cdr: f32) {
        let g = &self.g;
        let u = &g.units[0];
        let fx = &self.fx;
        let hero = self.hero;
        let (name, _, cost, cool) = SPELLS[hero][i];
        let base = ability(i);
        let rank = g.rank(0, i);
        let learned = rank > 0;
        let learnable = g.can_learn(0, i);
        let mana_ok = u.mana >= cost;
        let cd = u.cd[i];
        let ready = learned && cd <= 0. && mana_ok;
        let now = get_time() as f32;
        let press = fx.press[i];
        let lift = fx.lift[i] * (1. - press);
        let fail = fx.fail[i];
        let dip = base.w * 0.03 * press;
        let mut r = Rect::new(
            base.x + dip,
            base.y + dip + 2. * press - 3. * lift,
            base.w - dip * 2.,
            base.h - dip * 2.,
        );
        if fail > 0. {
            r.x += (fail * 40.).sin() * 3. * fail;
        }
        let c = r.center();
        if lift > 0.01 {
            paint::glow(r, GOLD.with_alpha(0.3 * lift), 1.14);
        }
        draw_rectangle(
            r.x - 1.,
            r.y - 1.,
            r.w + 2.,
            r.h + 2.,
            Color::new(0., 0., 0., 0.92),
        );
        let tint = if !learned {
            Color::new(0.6, 0.6, 0.64, 1.)
        } else if !mana_ok {
            Color::new(0.56, 0.7, 1., 1.)
        } else {
            WHITE
        };
        icons::spell(hero, i, r, !learned || !mana_ok, tint);
        let cooling = learned && cd > 0.;
        if cooling {
            sweep_over(
                r,
                (cd / (cool * cdr).max(0.1)).clamp(0., 1.),
                Color::new(0., 0., 0., 0.62),
            );
        } else if !learned {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0., 0., 0., 0.32));
        }
        let rt = fx.ready[i];
        if rt > 0. {
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                Color::new(1., 0.96, 0.82, 0.55 * rt * rt),
            );
        }
        if fail > 0. {
            draw_rectangle(r.x, r.y, r.w, r.h, FAIL_C.with_alpha(0.5 * fail));
        }
        let frame = if ready {
            WHITE
        } else if learned {
            Color::new(0.8, 0.8, 0.82, 1.)
        } else {
            Color::new(0.56, 0.56, 0.6, 1.)
        };
        paint::frame(r, i == 3, mix(frame, WHITE, lift));
        // hotkey cap, top left
        let key = Rect::new(r.x + 3., r.y + 3., 19., 19.);
        draw_rectangle(
            key.x,
            key.y,
            key.w,
            key.h,
            Color::new(0.02, 0.03, 0.04, 0.84),
        );
        draw_rectangle_lines(key.x, key.y, key.w, key.h, 1., GOLD.with_alpha(0.4));
        ui.mid(KEYS[i], key.center().x, key.bottom() - 4.5, 14., LIGHT);
        // mana cost badge, bottom right: bright and pulsing while the hero is short
        if cost > 0. {
            let t = format!("{cost:.0}");
            let w = ui.width(&t, 13.) + 10.;
            let mb = Rect::new(r.right() - w - 3., r.bottom() - 19., w, 16.);
            let pulse = if mana_ok {
                0.
            } else {
                0.5 + 0.5 * (now * 6.).sin()
            };
            let back = if mana_ok {
                color_u8!(14, 32, 80, 232)
            } else {
                icons::lighten(color_u8!(30, 78, 200, 245), 0.15 * pulse)
            };
            draw_rectangle(mb.x, mb.y, mb.w, mb.h, back);
            draw_rectangle_lines(
                mb.x,
                mb.y,
                mb.w,
                mb.h,
                1.,
                MANA_C.with_alpha(if mana_ok { 0.5 } else { 1. }),
            );
            ui.mid(
                &t,
                mb.center().x,
                mb.bottom() - 3.5,
                13.,
                if mana_ok {
                    color_u8!(168, 204, 255, 255)
                } else {
                    WHITE
                },
            );
        }
        if cooling {
            let s = if cd < 1. {
                format!("{cd:.1}")
            } else {
                format!("{:.0}", cd.ceil())
            };
            outlined(ui, &s, c.x, c.y + 10., 28., WHITE, true);
        } else if !learned {
            let need = Game::rank_level(i, 0);
            let label = if learnable {
                "Learn".to_string()
            } else if u.level < need {
                format!("Lv {need}")
            } else {
                String::new()
            };
            outlined(
                ui,
                &label,
                c.x,
                c.y + 6.,
                17.,
                if learnable { GOLD } else { SOFT },
                false,
            );
        }
        if rt > 0. {
            paint::ring(
                r,
                icons::lighten(GOLD, 0.25).with_alpha(rt),
                1. + (1. - rt) * 0.4,
            );
        }
        if fail > 0. {
            paint::ring(r, FAIL_C.with_alpha(fail), 1.05);
        }
        rank_pips(i, rank, base);
        ui.fit(
            name,
            base.center().x,
            NAME_Y,
            12.,
            if learned { LIGHT } else { SOFT },
            90.,
        );
        if learnable {
            learn_plus(ui, i, base, now);
        }
    }

    /// Inventory slot `s` holding item `k`: tier frame, sweep and key for actives, a sheen
    /// crossing passives now and then.
    pub(super) fn item_slot(&self, ui: &Ui, s: usize, k: usize) {
        let g = &self.g;
        let fx = &self.fx;
        let base = slot(s);
        let j = sim::active_slot(k);
        let now = get_time() as f32;
        let lift = fx.slot_lift[s];
        let press = j.map_or(0., |j| fx.item_press[j]);
        let fail = j.map_or(0., |j| fx.item_fail[j]);
        let dip = base.w * 0.03 * press;
        let mut r = Rect::new(
            base.x + dip,
            base.y + dip + 2. * press - 2. * lift * (1. - press),
            base.w - dip * 2.,
            base.h - dip * 2.,
        );
        if fail > 0. {
            r.x += (fail * 40.).sin() * 2.5 * fail;
        }
        let c = r.center();
        let tc = icons::tier_color(k);
        if lift > 0.01 {
            paint::glow(r, tc.with_alpha(0.3 * lift), 1.16);
        }
        draw_rectangle(
            r.x - 2.,
            r.y - 2.,
            r.w + 4.,
            r.h + 4.,
            Color::new(0., 0., 0., 0.9),
        );
        icons::item(k, r, 1.);
        if k == sim::BLOODMOON_FANG && g.inner.ex[0].blood {
            draw_rectangle_lines(r.x - 2., r.y - 2., r.w + 4., r.h + 4., 2., BLOOD_C);
            ui.mid("ON", r.right() - 14., r.y + 13., 10., BLOOD_C);
        }
        if k == sim::WATCHLIGHT {
            paint::bevel(r, icons::lighten(tc, 0.2 * lift));
            let key = Rect::new(r.x + 2., r.y + 2., 16., 16.);
            draw_rectangle(
                key.x,
                key.y,
                key.w,
                key.h,
                Color::new(0.02, 0.03, 0.04, 0.84),
            );
            draw_rectangle_lines(key.x, key.y, key.w, key.h, 1., GOLD.with_alpha(0.55));
            ui.mid(
                item_key(k, s),
                key.center().x,
                key.bottom() - 3.5,
                12.,
                WARD_C,
            );
            let n = format!("×{}", g.units[0].items[k]);
            outlined(ui, &n, r.right() - 14., r.bottom() - 4., 14., LIGHT, false);
            return;
        }
        let Some(j) = j else {
            // a slow sheen crossing the icon every few seconds, each slot in its own time
            let ph = (now * 0.42 + s as f32 * 0.37) % 3.2;
            if ph < 1. {
                paint::sheen(r, ph, 0.32);
            }
            paint::bevel(r, icons::lighten(tc, 0.2 * lift));
            return;
        };
        let left = g.item_cooldown(0, j);
        let full = sim::ITEM_COOLDOWN.get(j).copied().unwrap_or(1.);
        if left > 0. {
            sweep_over(
                r,
                (left / full.max(0.1)).clamp(0., 1.),
                Color::new(0., 0., 0., 0.62),
            );
        }
        let rt = fx.item_ready[j];
        if rt > 0. {
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                Color::new(1., 0.96, 0.82, 0.5 * rt * rt),
            );
        }
        if fail > 0. {
            draw_rectangle(r.x, r.y, r.w, r.h, FAIL_C.with_alpha(0.5 * fail));
        }
        paint::bevel(r, icons::lighten(tc, 0.2 * lift));
        let key = Rect::new(r.x + 2., r.y + 2., 16., 16.);
        draw_rectangle(
            key.x,
            key.y,
            key.w,
            key.h,
            Color::new(0.02, 0.03, 0.04, 0.84),
        );
        draw_rectangle_lines(
            key.x,
            key.y,
            key.w,
            key.h,
            1.,
            icons::TIER_COLS[icons::Tier::Active as usize].with_alpha(0.55),
        );
        ui.mid(
            item_key(k, s),
            key.center().x,
            key.bottom() - 3.5,
            12.,
            LIGHT,
        );
        if left > 0. {
            outlined(
                ui,
                &format!("{:.0}", left.ceil()),
                c.x,
                c.y + 9.,
                24.,
                WHITE,
                true,
            );
        }
        if rt > 0. {
            paint::ring(
                r,
                icons::lighten(GOLD, 0.25).with_alpha(rt),
                1. + (1. - rt) * 0.4,
            );
        }
        if fail > 0. {
            paint::ring(r, FAIL_C.with_alpha(fail), 1.05);
        }
    }

    /// An empty inventory slot.
    pub(super) fn empty_slot(&self, s: usize) {
        let r = slot(s);
        draw_rectangle(
            r.x - 2.,
            r.y - 2.,
            r.w + 4.,
            r.h + 4.,
            Color::new(0., 0., 0., 0.75),
        );
        paint::empty_slot(r);
        paint::bevel(r, Color::new(0.42, 0.46, 0.5, 0.8));
    }

    /// The player's effects as icons over the console, debuffs first, up to `limit`
    /// (x); returns the hovered one (`icons::STATUS` index, value, rect).
    pub(super) fn status_icons(&self, ui: &Ui, limit: f32) -> Option<(usize, f32, Rect)> {
        let g = &self.g;
        if g.units[0].hp <= 0. {
            return None;
        }
        let v = status_values(g);
        let mut x = 360.;
        let mut hover = None;
        for buffs in [false, true] {
            for (k, s) in icons::STATUS.iter().enumerate() {
                if v[k] <= 0. || s.buff != buffs || x + STATUS_SIZE > limit {
                    continue;
                }
                let r = Rect::new(x, STATUS_Y, STATUS_SIZE, STATUS_SIZE);
                draw_rectangle(
                    r.x - 1.,
                    r.y - 1.,
                    r.w + 2.,
                    r.h + 2.,
                    Color::new(0., 0., 0., 0.9),
                );
                icons::status(k, r);
                // the time gone, as a sweep growing clockwise from 12 o'clock
                let max = self.fx.status_max[k];
                if max > 0. {
                    let gone = 1. - (v[k] / max).clamp(0., 1.);
                    if gone > 0. && !paint::sweep(r, gone, Color::new(0., 0., 0., 0.55), true) {
                        sweep(r, gone, Color::new(0., 0., 0., 0.55));
                    }
                }
                paint::bevel(
                    r,
                    if s.buff {
                        icons::BUFF_EDGE
                    } else {
                        icons::DEBUFF_EDGE
                    },
                );
                let cap = if k == EDGE {
                    format!("+{:.0}", self.g.edge_damage(0))
                } else if k == SHIELD {
                    format!("{:.0}", v[k])
                } else if v[k] >= 60. {
                    format!("{:.0}m", (v[k] / 60.).ceil())
                } else if v[k] < 1. {
                    format!("{:.1}", v[k])
                } else {
                    format!("{:.0}", v[k].ceil())
                };
                let w = ui.width(&cap, 12.);
                outlined(
                    ui,
                    &cap,
                    r.right() - w * 0.5 - 2.,
                    r.bottom() - 2.,
                    12.,
                    LIGHT,
                    false,
                );
                if r.contains(ui.mouse) {
                    hover = Some((k, v[k], r));
                }
                x += STATUS_STEP;
            }
        }
        hover
    }

    /// Hovering effect `k` (value `v`, icon `r`): its name and what it does now.
    pub(super) fn status_tip(&self, ui: &Ui, k: usize, v: f32, r: Rect) {
        let s = &icons::STATUS[k];
        let ex = &self.g.inner.ex[0];
        let detail = match k {
            SHIELD => format!("Absorbs the next {v:.0} damage"),
            SLOW => format!(
                "{:.0}% slower    •    {} left",
                ex.slow_pct * 100.,
                secs((v * 10.).ceil() / 10.)
            ),
            ARMOR => format!(
                "+{:.0} armour    •    {} left",
                ex.armor,
                secs((v * 10.).ceil() / 10.)
            ),
            EDGE => format!(
                "{} notches    •    +{} attack damage",
                ex.edge,
                self.g.edge_damage(0)
            ),
            EMBER => format!(
                "Fades in {}:{:02}    •    you rise {} after you fall",
                v as u32 / 60,
                v as u32 % 60,
                secs(sim::EMBER_REVIVE)
            ),
            PEARL => format!(
                "Healing to full    •    a blow breaks it    •    {} left",
                secs((v * 10.).ceil() / 10.)
            ),
            _ => format!("{} left", secs((v * 10.).ceil() / 10.)),
        };
        let w = ui.width(s.label, 17.).max(ui.width(&detail, 14.)) + 28.;
        let b = Rect::new((r.x - 6.).min(1430. - w), r.y - 64., w, 56.);
        panel(
            b,
            INK,
            if s.buff {
                icons::BUFF_EDGE
            } else {
                icons::DEBUFF_EDGE
            },
        );
        ui.text(
            s.label,
            b.x + 14.,
            b.y + 24.,
            17.,
            icons::lighten(s.col, 0.2),
        );
        ui.text(&detail, b.x + 14., b.y + 45., 14., SOFT);
    }

    /// Tharvok's relics the hero carries, over the gold (the Godot client's relic chips),
    /// each led by its icon in the relic tier: the Tide Ember with the time before it fades
    /// (its bar runs down), the Deep Pearls with their count and key (V drinks one; greyed
    /// while it can't be drunk, a bar while one heals). Returns the hovered one.
    pub(super) fn relic_chips(&self, ui: &Ui) -> Option<(usize, Rect)> {
        let g = &self.g;
        let ex = &g.inner.ex[0];
        let ember = (ex.ember - g.time).max(0.);
        let pearls = ex.pearls;
        if ember <= 0. && pearls == 0 {
            return None;
        }
        let both = ember > 0. && pearls > 0;
        let b = bag();
        let row = Rect::new(b.x, b.y - 40., b.w, 32.);
        let w = if both { (row.w - 6.) * 0.5 } else { row.w };
        let mut x = row.x;
        let mut hover = None;
        if ember > 0. {
            let r = Rect::new(x, row.y, w, row.h);
            panel(r, INK, TIDE_C.with_alpha(0.85));
            relic_icon(relic_icon_rect(r), 0, 1.);
            let left = format!("{}:{:02}", ember as u32 / 60, ember as u32 % 60);
            let tw = ui.width(&left, 14.);
            let label = if both { "Ember" } else { "Tide Ember" };
            // the name only where it clears the time (two chips side by side are narrow)
            if RELIC_TEXT_X + ui.width(label, 15.) + 6. + tw + 8. <= r.w {
                ui.text(label, r.x + RELIC_TEXT_X, r.y + 21., 15., TIDE_C);
            }
            ui.text(&left, r.right() - 8. - tw, r.y + 21., 14., LIGHT);
            let frac = (ember / sim::EMBER_LIFE).clamp(0., 1.);
            draw_rectangle(
                r.x + 32.,
                r.bottom() - 5.,
                (r.w - 34.) * frac,
                3.,
                TIDE_C.with_alpha(0.85),
            );
            if r.contains(ui.mouse) {
                hover = Some((0, r));
            }
            x += w + 6.;
        }
        if pearls > 0 {
            let r = Rect::new(x, row.y, w, row.h);
            let ready = g.pearl_ready(0);
            let hot = r.contains(ui.mouse);
            panel(
                r,
                if hot { Color::from_hex(0x1c2e3a) } else { INK },
                if ready {
                    PEARL_C
                } else {
                    icons::darken(SOFT, 0.3)
                },
            );
            let ic = relic_icon_rect(r);
            relic_icon(ic, 1, if ready { 1. } else { 0.5 });
            if pearls > 1 {
                outlined(
                    ui,
                    &pearls.to_string(),
                    ic.right() - 3.,
                    ic.bottom() - 1.,
                    12.,
                    LIGHT,
                    false,
                );
            }
            let key = Rect::new(r.right() - 23., r.y + 7., 17., 17.);
            let label = if both { "Pearl" } else { "Deep Pearl" };
            if RELIC_TEXT_X + ui.width(label, 15.) + 6. <= key.x - r.x {
                ui.text(
                    label,
                    r.x + RELIC_TEXT_X,
                    r.y + 21.,
                    15.,
                    if ready { PEARL_C } else { SOFT },
                );
            }
            draw_rectangle(
                key.x,
                key.y,
                key.w,
                key.h,
                Color::new(0.02, 0.03, 0.04, 0.84),
            );
            draw_rectangle_lines(
                key.x,
                key.y,
                key.w,
                key.h,
                1.,
                icons::TIER_COLS[icons::Tier::Relic as usize].with_alpha(0.6),
            );
            ui.mid(
                "V",
                key.center().x,
                key.bottom() - 4.,
                13.,
                if ready { LIGHT } else { SOFT },
            );
            if ex.pearl_t > 0. {
                let heal = (ex.pearl_t / sim::PEARL_TIME).clamp(0., 1.);
                draw_rectangle(r.x + 32., r.bottom() - 5., (r.w - 34.) * heal, 3., HEAL_C);
            }
            if hot {
                hover = Some((1, r));
            }
        }
        hover
    }

    /// Hovering relic chip `k` (`r`): the relic's icon, name and tier, what it does (its
    /// times from the sim), then how long the Ember has left or how many Pearls are held.
    pub(super) fn relic_tip(&self, ui: &Ui, k: usize, r: Rect) {
        let g = &self.g;
        let ex = &g.inner.ex[0];
        let (name, lines) = if k == 0 {
            let left = (ex.ember - g.time).max(0.);
            (
                "Tide Ember",
                [
                    format!(
                        "When you fall, you rise where you fell {} later.",
                        secs(sim::EMBER_REVIVE)
                    ),
                    format!(
                        "Unused, it fades {:.0} minutes after Tharvok falls.",
                        sim::EMBER_LIFE / 60.
                    ),
                    format!("Fades in {}:{:02}", left as u32 / 60, left as u32 % 60),
                ],
            )
        } else {
            let held = if ex.pearls > 1 {
                format!("    •    {} held", ex.pearls)
            } else {
                String::new()
            };
            (
                "Deep Pearl",
                [
                    format!(
                        "Drink to heal to full health and mana over {}.",
                        secs(sim::PEARL_TIME)
                    ),
                    "Any blow breaks the heal.".to_string(),
                    format!(
                        "{}{held}",
                        if g.pearl_ready(0) {
                            "V to drink"
                        } else {
                            "Not while healing or stunned"
                        }
                    ),
                ],
            )
        };
        let tc = icons::TIER_COLS[icons::Tier::Relic as usize];
        let text_w = lines.iter().map(|l| ui.width(l, 14.)).fold(0., f32::max);
        let w = (text_w + 92.).max(300.);
        let h = 74. + lines.len() as f32 * 18. + 4.;
        let b = Rect::new((r.right() - w).max(10.), r.y - h - 8., w, h);
        panel(b, INK, GOLD);
        let ic = Rect::new(b.x + 14., b.y + 14., 48., 48.);
        relic_icon(ic, k, 1.);
        ui.heading(
            name,
            ic.right() + 14.,
            b.y + 34.,
            20.,
            icons::lighten(if k == 0 { TIDE_C } else { PEARL_C }, 0.1),
        );
        ui.text("Relic of Tharvok", ic.right() + 14., b.y + 54., 13., tc);
        let mut y = b.y + 78.;
        for (n, l) in lines.iter().enumerate() {
            ui.text(
                l,
                ic.right() + 14.,
                y,
                14.,
                if n == 2 { SOFT } else { LIGHT },
            );
            y += 18.;
        }
    }

    /// "Level up": the learnable abilities' icons over the buttons, while a skill point
    /// waits. Returns the prompt's left edge (the effect row stops short of it).
    pub(super) fn skill_prompt(&self, ui: &Ui) -> f32 {
        let g = &self.g;
        let open: Vec<usize> = (0..4).filter(|&i| g.can_learn(0, i)).collect();
        if open.is_empty() || g.units[0].hp <= 0. {
            return f32::MAX;
        }
        let label = "Skill point";
        let w = ui.width(label, 15.) + 26. + open.len() as f32 * 30.;
        let cx = (ability(0).x + ability(3).right()) * 0.5;
        let b = Rect::new(cx - w * 0.5, STATUS_Y, w, STATUS_SIZE);
        panel(b, INK, GOLD.with_alpha(0.8));
        ui.text(label, b.x + 12., b.y + 21., 15., GOLD);
        let mut x = b.x + ui.width(label, 15.) + 20.;
        for i in open {
            let ic = Rect::new(x, b.y + 5., 22., 22.);
            draw_rectangle(ic.x - 1., ic.y - 1., ic.w + 2., ic.h + 2., BLACK);
            icons::spell(self.hero, i, ic, false, WHITE);
            draw_rectangle_lines(ic.x, ic.y, ic.w, ic.h, 1., GOLD.with_alpha(0.8));
            outlined(
                ui,
                KEYS[i],
                ic.right() - 4.,
                ic.bottom() - 1.,
                11.,
                LIGHT,
                false,
            );
            x += 30.;
        }
        b.x
    }

    /// Ability `i`'s tooltip: its painting beside the name in the display font and its
    /// rank; a row of mana, cooldown and reach; the description; then each number at
    /// this rank, the next rank's in green, and what it scales with. Every number comes
    /// from the sim (the shared kit), as in the Godot client.
    pub(super) fn spell_tip(&self, ui: &Ui, i: usize) {
        let g = &self.g;
        let hero = self.hero;
        let u = &g.units[0];
        let (name, desc, cost, cool) = SPELLS[hero][i];
        let a = kit::ability(hero, i);
        let rank = g.rank(0, i);
        let top = sim::MAX_RANK[i];
        let it = Game::item_stats(&u.items);
        let cdr = it.cooldown.min(0.4);
        let (ap, atk) = (it.power, g.attack_damage(0));
        // [label, now, next, scaling, colour]
        let mut rows: Vec<(String, String, String, String, Color)> = vec![];
        match a.aim {
            Aim::Line => rows.push((
                "Length".into(),
                format!("{:.0}", a.range),
                String::new(),
                format!("{:.0} wide", a.radius * 2.),
                LIGHT,
            )),
            Aim::Cone => rows.push((
                "Reach".into(),
                format!("{:.0}", a.range),
                String::new(),
                "60° cone".into(),
                LIGHT,
            )),
            _ => {}
        }
        let area = matches!(a.aim, Aim::Point | Aim::SelfCast)
            || (matches!(a.aim, Aim::Dash) && a.radius > 60.);
        if a.radius > 0. && area {
            rows.push((
                "Area".into(),
                format!("{:.0}", a.radius),
                String::new(),
                "radius".into(),
                LIGHT,
            ));
        }
        for s in a.stats {
            let now = if rank > 0 {
                tip_value(s.at(rank, ap, atk), s.measure)
            } else {
                "–".into()
            };
            let mut next = if rank < top {
                tip_value(s.at(rank + 1, ap, atk), s.measure)
            } else {
                String::new()
            };
            if next == now {
                next.clear();
            }
            let mut scale = vec![];
            if s.ap > 0. {
                scale.push(format!("+{:.0}% AP", s.ap * 100.));
            }
            if s.atk > 0. {
                scale.push(format!("+{:.0}% ATK", s.atk * 100.));
            }
            rows.push((
                s.label.into(),
                now,
                next,
                scale.join("  "),
                stat_color(s.label),
            ));
        }
        let lines = wrap(ui, desc, 15., 532.);
        let h = 112. + lines.len() as f32 * 19. + rows.len() as f32 * 21. + 30.;
        let w = 564.;
        let cx = (ability(0).x + ability(3).right()) * 0.5;
        let r = Rect::new(
            (cx - w * 0.5).clamp(8., 1432. - w),
            (756. - h).max(64.),
            w,
            h,
        );
        panel(r, INK, GOLD);
        let ic = Rect::new(r.x + 14., r.y + 14., 56., 56.);
        draw_rectangle(ic.x - 1., ic.y - 1., ic.w + 2., ic.h + 2., BLACK);
        icons::spell(
            hero,
            i,
            ic,
            rank == 0,
            if rank == 0 {
                Color::new(0.6, 0.6, 0.64, 1.)
            } else {
                WHITE
            },
        );
        paint::frame(ic, i == 3, WHITE);
        ui.heading(name, ic.right() + 16., r.y + 40., 24., GOLD);
        let sub = if i == 3 {
            format!("Rank {rank} of {top}    •    Ultimate")
        } else {
            format!("Rank {rank} of {top}")
        };
        ui.text(&sub, ic.right() + 16., r.y + 62., 14., SOFT);
        // mana, cooldown (with what cooldown reduction took off) and reach
        let mut x = ic.right() + 16.;
        let y = r.y + 88.;
        mark("mana", vec2(x + 7., y - 5.), 9., MANA_C);
        ui.text(&format!("{cost:.0}"), x + 18., y, 15., MANA_C);
        x += 30. + ui.width(&format!("{cost:.0}"), 15.);
        mark("cooldown", vec2(x + 7., y - 5.), 9., LIGHT);
        let cd = secs(cool * (1. - cdr));
        ui.text(&cd, x + 18., y, 15., LIGHT);
        x += 24. + ui.width(&cd, 15.);
        if cdr > 0. {
            let note = format!("({}, −{:.0}%)", secs(cool), cdr * 100.);
            ui.text(&note, x, y, 13., SOFT);
            x += 12. + ui.width(&note, 13.);
        }
        let reach = match a.aim {
            Aim::Point | Aim::Unit => Some(a.range),
            Aim::Dash => Some(a.reach[rank.clamp(1, 4) - 1]),
            _ => None,
        };
        if let Some(reach) = reach.filter(|&v| v > 0.) {
            x += 6.;
            mark("range", vec2(x + 7., y - 5.), 9., SOFT);
            ui.text(&format!("{reach:.0}"), x + 18., y, 15., LIGHT);
        }
        let mut y = r.y + 116.;
        for l in &lines {
            ui.text(l, r.x + 16., y, 15., LIGHT);
            y += 19.;
        }
        y += 6.;
        for (label, now, next, scale, col) in &rows {
            ui.text(label, r.x + 16., y, 14., SOFT);
            ui.text(now, r.x + 196., y, 15., *col);
            if !next.is_empty() {
                ui.text(
                    &format!("→  {next}"),
                    r.x + 196. + ui.width(now, 15.) + 12.,
                    y,
                    14.,
                    BUFFED,
                );
            }
            let mut sx = r.x + 372.;
            // scalings in their stat's colour; a note such as "120 wide" in gold, as hud.gd
            for part in scale.split("  ").filter(|p| !p.is_empty()) {
                let c = if part.ends_with(" AP") {
                    AP_C
                } else if part.ends_with(" ATK") {
                    ATK_C
                } else {
                    GOLD.with_alpha(0.85)
                };
                ui.text(part, sx, y, 13., c);
                sx += ui.width(part, 13.) + 12.;
            }
            y += 21.;
        }
        let key = KEYS[i];
        // while our team holds the Gloamwell's Favor, the footer says what it adds to this spell
        let favor = g.inner.shrine.favor[u.team];
        if favor > 0. && a.stats.iter().any(|s| s.probe.favored()) {
            ui.mid(
                &format!(
                    "Gloamwell's Favor: this spell's damage +{:.0}% for {:.0} s",
                    sim::FAVOR_DAMAGE * 100.,
                    favor.ceil()
                ),
                r.center().x,
                r.bottom() - 10.,
                13.,
                SHRINE_C,
            );
        } else {
            ui.mid(
                &format!("{key} cast    •    Ctrl + {key} learn"),
                r.center().x,
                r.bottom() - 10.,
                13.,
                SOFT,
            );
        }
    }

    /// Item `k`'s tooltip: its icon in its tier's frame, name, tier, what it gives (and
    /// does, for an active) and its resale.
    pub(super) fn item_tip(&self, ui: &Ui, k: usize, slot: usize) {
        let (name, desc, _) = SHOP[k];
        let t = icons::tier(k);
        let tc = icons::TIER_COLS[t as usize];
        let w = if sim::active_slot(k).is_some() {
            560.
        } else {
            440.
        };
        let lines = wrap(ui, desc, 14., w - 92.);
        let h = 74. + lines.len() as f32 * 18. + 22.;
        let r = Rect::new(1180. - w, 756. - h, w, h);
        panel(r, INK, GOLD);
        let ic = Rect::new(r.x + 14., r.y + 14., 48., 48.);
        draw_rectangle(ic.x - 2., ic.y - 2., ic.w + 4., ic.h + 4., BLACK);
        icons::item(k, ic, 1.);
        paint::bevel(ic, tc);
        ui.heading(name, ic.right() + 14., r.y + 34., 20., GOLD);
        ui.text(
            icons::TIER_NAMES[t as usize],
            ic.right() + 14.,
            r.y + 54.,
            13.,
            tc,
        );
        if sim::active_slot(k).is_some() {
            ui.text(
                &format!("{} to use", item_key(k, slot)),
                r.right() - 84.,
                r.y + 34.,
                15.,
                tc,
            );
        }
        let mut y = r.y + 78.;
        for l in &lines {
            ui.text(l, ic.right() + 14., y, 14., LIGHT);
            y += 18.;
        }
        ui.text(
            &format!(
                "Right-click at the fountain to sell for {} gold",
                Game::sell_value(k)
            ),
            ic.right() + 14.,
            r.bottom() - 10.,
            12.,
            SOFT,
        );
    }
}

/// Ability `i`'s ranks under its button: a gold diamond per rank learned, a dark one per
/// rank to come (inset on the ultimate, clear of its frame's corner studs).
fn rank_pips(i: usize, rank: usize, base: Rect) {
    let mx = sim::MAX_RANK[i];
    let inset = if i == 3 { 12. } else { 6. };
    let step = (base.w - inset * 2.) / mx.max(1) as f32;
    let k = 4.;
    for j in 0..mx {
        let p = vec2(base.x + inset + (j as f32 + 0.5) * step, PIP_Y);
        diamond(p, k + 1.5, Color::new(0., 0., 0., 0.9));
        let on = j < rank;
        diamond(
            p,
            k,
            if on {
                GOLD
            } else {
                Color::new(0.07, 0.09, 0.12, 1.)
            },
        );
        if on {
            draw_triangle(
                p + vec2(0., -k),
                p + vec2(k, 0.),
                p + vec2(-k, 0.),
                icons::lighten(GOLD, 0.35),
            );
        } else {
            let pts = [
                p + vec2(0., -k),
                p + vec2(k, 0.),
                p + vec2(0., k),
                p + vec2(-k, 0.),
            ];
            for e in 0..4 {
                let (a, b) = (pts[e], pts[(e + 1) % 4]);
                draw_line(a.x, a.y, b.x, b.y, 1., SOFT.with_alpha(0.45));
            }
        }
    }
}

/// The gold "+" on ability `i`'s top right corner while a skill point can go into it,
/// bouncing gently; its click area (`learn_badge`) stays put.
fn learn_plus(ui: &Ui, i: usize, base: Rect, now: f32) {
    let hot = learn_badge(i).contains(ui.mouse);
    let bounce = (now * 3.2 + i as f32 * 0.6).sin().abs() * 4.;
    let c = vec2(base.right() - 4., base.y - bounce);
    draw_circle(
        c.x,
        c.y + 2.5 + bounce * 0.4,
        14.,
        Color::new(0., 0., 0., 0.45),
    );
    draw_circle(c.x, c.y, 14., color_u8!(31, 20, 5, 255));
    draw_circle(c.x, c.y, 12.6, GOLD_DEEP);
    draw_circle(
        c.x,
        c.y - 0.8,
        11.2,
        if hot {
            icons::lighten(GOLD, 0.18)
        } else {
            GOLD
        },
    );
    draw_circle(c.x - 3., c.y - 4.5, 4.5, Color::new(1., 1., 1., 0.32));
    ui.mid("+", c.x, c.y + 8., 24., INK);
}
