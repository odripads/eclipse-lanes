//! Presentation that reacts to the sim's cues: the illustrated kill feed, announcer
//! banners, gold and deny popups, hit flashes, death bursts, camera shake and the
//! closing shot when a core falls. Reads cues with its own cursor, so nothing else
//! that consumes them is affected; positional effects only show what Dawn sees.
use super::*;
use eclipse_lanes::sim::Cue;

/// Seconds the closing shot plays before the match report.
pub const ENDING: f32 = 5.2;
const MULTI: [&str; 6] = [
    "",
    "",
    "Double Kill",
    "Triple Kill",
    "Massacre",
    "Annihilation",
];
/// Match the announcer's lines (vo_streak3 .. vo_streak9).
const STREAKS: [&str; 7] = [
    "Bloodlust",
    "Relentless",
    "Untamed",
    "Merciless",
    "Ascendant",
    "Mythic",
    "Total Eclipse",
];

#[derive(Clone, Copy, PartialEq)]
enum Who {
    Hero(usize),
    Tower,
    Creeps,
    /// Tharvok, the Undertide.
    Boss,
    Nobody,
}

struct Row {
    t: f32,
    killer: Who,
    k_team: usize,
    victim: Who,
    v_team: usize,
    assists: usize,
}

struct Pop {
    t: f32,
    at: Vec2,
    text: String,
    col: Color,
    size: f32,
}

struct Burst {
    t: f32,
    at: Vec2,
    team: usize,
    kind: Kind,
}

struct Banner {
    t: f32,
    title: String,
    sub: String,
    team: usize,
}

#[derive(Default)]
pub struct Juice {
    seen: u64,
    feed: Vec<Row>,
    pops: Vec<Pop>,
    bursts: Vec<Burst>,
    banners: Vec<Banner>,
    /// Last time each unit (by id) took a hit.
    flash: std::collections::HashMap<usize, f32>,
    /// Where the player's latest last hit fell (its bounty pops there).
    last_hit: Option<(f32, Vec2)>,
    /// Camera shake: (sim time it started, strength in world units).
    shake: (f32, f32),
    /// The fallen core: (unit index, where).
    pub core: Option<(usize, Vec2)>,
    levels: Vec<(f32, usize)>,
}

impl Juice {
    fn kick(&mut self, now: f32, strength: f32) {
        let left = self.shake.1 * (1. - (now - self.shake.0) / 0.45).max(0.);
        if strength > left {
            self.shake = (now, strength);
        }
    }

    fn banner(&mut self, now: f32, title: &str, sub: String, team: usize) {
        if self.banners.len() < 4 {
            self.banners.push(Banner {
                t: now,
                title: title.to_string(),
                sub,
                team,
            });
        }
    }

    /// Read the cues the sim pushed since the last call.
    pub fn update(&mut self, g: &Game, cam: Vec2) {
        let now = g.time;
        let fresh: Vec<_> = g.cues_since(self.seen).copied().collect();
        self.seen = g.inner.cue_seq;
        let near = |p: Vec2| (p.x - cam.x).abs() < 900. && (p.y - cam.y).abs() < 600.;
        let who = |i: usize| match g.units.get(i).map(|u| u.kind) {
            Some(Kind::Hero(h)) => Who::Hero(h),
            Some(Kind::Tower) | Some(Kind::Core) => Who::Tower,
            Some(Kind::Boss) => Who::Boss,
            Some(_) => Who::Creeps,
            None => Who::Nobody,
        };
        let name = |i: usize| g.hero_of(i).map_or("", |h| HEROES[h]);
        for c in fresh {
            // fog of war, by the sim's rule: Hidden shows nothing; Announced (an
            // enemy hero falling in the fog) only reaches the kill feed
            let heard = c.heard_by(0);
            if heard == sim::Heard::Hidden {
                continue;
            }
            let visible = heard == sim::Heard::Seen;
            match c.cue {
                Cue::AttackHit { tgt, .. } => {
                    if let Some(u) = g.units.get(tgt) {
                        self.flash.insert(u.id, now);
                    }
                }
                Cue::Death { unit, killer } => {
                    let u = &g.units[unit];
                    if visible {
                        self.bursts.push(Burst {
                            t: now,
                            at: c.pos,
                            team: u.team,
                            kind: u.kind,
                        });
                    }
                    match u.kind {
                        Kind::Hero(_) => {
                            let assists = (0..10)
                                .filter(|&j| {
                                    j != killer
                                        && g.units[j].team != u.team
                                        && g.inner.ex[unit].assist_by[j] > 0.
                                        && now - g.inner.ex[unit].assist_by[j] < sim::ASSIST_WINDOW
                                })
                                .count();
                            let k_team = g.units.get(killer).map_or(1 - u.team, |k| k.team);
                            self.feed.push(Row {
                                t: now,
                                killer: if killer == unit {
                                    Who::Nobody
                                } else {
                                    who(killer)
                                },
                                k_team,
                                victim: who(unit),
                                v_team: u.team,
                                assists,
                            });
                            if near(c.pos) && visible {
                                self.kick(now, if unit == 0 { 16. } else { 9. });
                            }
                        }
                        Kind::Tower => {
                            self.feed.push(Row {
                                t: now,
                                killer: Who::Nobody,
                                k_team: 1 - u.team,
                                victim: Who::Tower,
                                v_team: u.team,
                                assists: 0,
                            });
                            if near(c.pos) {
                                self.kick(now, 18.);
                            }
                        }
                        Kind::Core => {
                            self.core = Some((unit, c.pos));
                        }
                        _ => {
                            if killer == 0 {
                                self.last_hit = Some((now, c.pos));
                            }
                        }
                    }
                }
                Cue::Bounty { src: 0, gold } => {
                    let at = match self.last_hit {
                        Some((t, p)) if (now - t).abs() < 0.05 => p,
                        _ => g.units[0].pos,
                    };
                    self.pops.push(Pop {
                        t: now,
                        at: at - vec2(0., 70.),
                        text: format!("+{gold}"),
                        col: GOLD,
                        size: if gold >= 100 { 26. } else { 20. },
                    });
                }
                Cue::Deny { victim, .. } => {
                    let team = g.units.get(victim).map_or(0, |v| v.team);
                    self.pops.push(Pop {
                        t: now,
                        at: c.pos - vec2(0., 74.),
                        text: "!".into(),
                        col: icons::lighten(TEAM[team], 0.25),
                        size: 34.,
                    });
                }
                Cue::Miss { src, tgt, cause }
                    if visible && tgt < g.units.len() && !g.hidden(tgt, 0) && near(c.pos) =>
                {
                    let at = g.units.get(tgt).map_or(c.pos, |u| u.pos);
                    let text = if src != 0 {
                        "miss"
                    } else {
                        match cause {
                            sim::MissCause::Uphill => "Uphill miss",
                            sim::MissCause::Evaded => "Evaded",
                        }
                    };
                    self.pops.push(Pop {
                        t: now,
                        at: at - vec2(0., 78.),
                        text: text.into(),
                        col: Color::new(0.82, 0.86, 0.9, 1.),
                        size: 22.,
                    });
                }
                Cue::LevelUp { unit } => {
                    if unit < g.units.len() {
                        self.levels.push((now, unit));
                    }
                }
                Cue::SpellImpact { slot: 3, .. } if near(c.pos) => self.kick(now, 7.),
                Cue::FirstBlood { killer } => {
                    let team = g.units[killer].team;
                    self.banner(now, "First Blood", name(killer).to_string(), team);
                }
                Cue::MultiKill { killer, n } => {
                    let team = g.units[killer].team;
                    self.banner(now, MULTI[n.clamp(2, 5)], name(killer).to_string(), team);
                }
                Cue::Streak { killer, n } if n >= 3 => {
                    let team = g.units[killer].team;
                    let sub = format!("{}  •  {n} kills in a row", name(killer));
                    self.banner(now, STREAKS[n.min(9) - 3], sub, team);
                }
                Cue::StreakBroken { victim, n } => {
                    let team = 1 - g.units[victim].team;
                    let sub = format!("{}'s {n}-kill streak is over", name(victim));
                    self.banner(now, "Shutdown", sub, team);
                }
                Cue::BossSlain { team, killer } => {
                    self.feed.push(Row {
                        t: now,
                        killer: who(killer),
                        k_team: team,
                        victim: Who::Boss,
                        v_team: eclipse_lanes::contract::NEUTRAL,
                        assists: 0,
                    });
                    let sub = format!("{} slew {}", ["Dawn", "Dusk"][team.min(1)], sim::BOSS_NAME);
                    self.banner(now, "The Undertide Falls", sub, team);
                }
                Cue::EmberSave { unit, .. } if unit < 10 => {
                    let team = g.units[unit].team;
                    let sub = format!("{} will rise again", name(unit));
                    self.banner(now, "Tide Ember", sub, team);
                }
                Cue::TowerFall { team } => {
                    let sub = format!("{} lost a tower", ["Dawn", "Dusk"][team]);
                    self.banner(now, "Tower Destroyed", sub, 1 - team);
                }
                Cue::Victory { .. } => {
                    if self.core.is_none() {
                        self.core = (10..g.units.len())
                            .find(|&i| g.units[i].kind == Kind::Core && g.units[i].hp <= 0.)
                            .map(|i| (i, g.units[i].pos));
                    }
                }
                _ => {}
            }
        }
        self.feed.retain(|r| now - r.t < 9.);
        if self.feed.len() > 5 {
            self.feed.remove(0);
        }
        self.pops.retain(|p| now - p.t < 1.3);
        self.bursts.retain(|b| now - b.t < 1.6);
        self.levels.retain(|l| now - l.0 < 1.2);
        self.flash.retain(|_, t| now - *t < 0.2);
        if let Some(b) = self.banners.first() {
            if now - b.t > 2.6 {
                self.banners.remove(0);
                if let Some(next) = self.banners.first_mut() {
                    next.t = now;
                }
            }
        }
    }

    /// Hit flash strength for unit `id` at `now`: a quick white pulse.
    pub fn flash(&self, id: usize, now: f32) -> f32 {
        self.flash
            .get(&id)
            .map_or(0., |t| (1. - (now - t) / 0.12).clamp(0., 1.).powi(2) * 0.38)
    }

    /// Camera offset from the current shake.
    pub fn offset(&self, now: f32) -> Vec2 {
        let (t0, s) = self.shake;
        let left = (1. - (now - t0) / 0.45).max(0.);
        if left <= 0. {
            return Vec2::ZERO;
        }
        let a = s * left * left;
        vec2((now * 91.).sin(), (now * 77. + 1.3).cos()) * a
    }
}

impl Match {
    /// Seconds of presentation time: the sim clock, running on through the closing shot.
    pub fn clock(&self) -> f32 {
        self.g.time + self.ending
    }

    /// The closing shot has played; show the match report.
    pub fn finished(&self) -> bool {
        self.g.winner.is_some() && self.ending >= ENDING
    }

    /// Smoke captures: jump into the closing shot.
    pub fn ending_at(&mut self, t: f32) {
        self.juice.update(&self.g, self.cam);
        self.ending = t;
        self.zoom = 1.;
        self.zoom_goal = 1.;
        if let Some((_, at)) = self.juice.core {
            self.cam = self.closing_goal(at);
        }
    }

    /// Where the closing shot frames the fallen core: just above it, inside the
    /// same bounds as play so the shot never runs far past the map edge.
    fn closing_goal(&self, at: Vec2) -> Vec2 {
        let margin = vec2(570., 280.) * self.zoom;
        let max = Vec2::splat(SIZE) - margin + vec2(0., 48.) * self.zoom;
        (at + vec2(0., 70.)).clamp(margin, max)
    }

    /// Advance the closing shot: ease the camera onto the fallen core.
    pub fn closing(&mut self, dt: f32) {
        self.juice.update(&self.g, self.cam);
        if self.ending == 0. {
            self.shop = false;
            self.juice.kick(self.g.time, 26.);
        }
        self.ending += dt;
        if let Some((_, at)) = self.juice.core {
            let k = 1. - (-3.2 * dt).exp();
            self.zoom += (1. - self.zoom) * k;
            self.zoom_goal = self.zoom;
            self.cam = self.cam.lerp(self.closing_goal(at), k);
        }
        self.follow = false;
    }

    /// How unit `i` is drawn this frame: outline, hit flash, forced death time.
    pub fn look(&self, i: usize, hover: Option<usize>) -> sprites::Look {
        let u = &self.g.units[i];
        let dead_for = match self.juice.core {
            Some((c, _)) if c == i && self.g.winner.is_some() => Some(self.ending),
            _ => None,
        };
        sprites::Look {
            rim: self.highlighted(i, hover),
            flash: self.juice.flash(u.id, self.g.time),
            dead_for,
        }
    }

    /// World-space juice, drawn over the units: death bursts, level-ups, popups and
    /// the fallen core's explosions.
    pub fn world_fx(&self, ui: &Ui) {
        let g = &self.g;
        let now = g.time;
        for b in &self.juice.bursts {
            let t = (now - b.t) / 1.6;
            burst(b, t);
        }
        for &(t0, i) in &self.juice.levels {
            let t = (now - t0) / 1.2;
            let p = g.units[i].pos;
            let fade = 1. - t;
            for k in 0..3 {
                let r = 26. + 40. * t + k as f32 * 9.;
                draw_ellipse_lines(
                    p.x,
                    p.y - k as f32 * 22. * t,
                    r,
                    r * 0.42,
                    0.,
                    3.,
                    GOLD.with_alpha(fade * (0.9 - k as f32 * 0.25)),
                );
            }
            for k in 0..8 {
                let a = k as f32 * 0.785 + t * 2.;
                let q = p + Vec2::from_angle(a) * vec2(34., 14.) - vec2(0., 20. + 90. * t);
                diamond(q, 4. * fade, GOLD.with_alpha(fade));
            }
        }
        for pop in &self.juice.pops {
            let t = (now - pop.t) / 1.3;
            let rise = 46. * (1. - (1. - t).powi(2));
            let a = if t < 0.7 { 1. } else { 1. - (t - 0.7) / 0.3 };
            let scale = if t < 0.12 { 0.6 + t / 0.12 * 0.4 } else { 1. };
            let p = pop.at - vec2(0., rise);
            let size = pop.size * scale * self.zoom.max(1.);
            ui.mid(
                &pop.text,
                p.x + 2.,
                p.y + 2.,
                size,
                BLACK.with_alpha(0.7 * a),
            );
            ui.mid(&pop.text, p.x, p.y, size, pop.col.with_alpha(a));
        }
        if let (Some((_, at)), true) = (self.juice.core, g.winner.is_some()) {
            core_blast(at, self.ending);
        }
    }

    /// Screen-space juice: kill feed, banners and the closing shot's frame.
    pub fn screen_fx(&self, ui: &Ui) {
        let g = &self.g;
        let now = g.time;
        if self.ending > 0. {
            self.closing_frame(ui);
            return;
        }
        // kill feed, newest at the top, under the pause button
        for (k, r) in self.juice.feed.iter().rev().enumerate() {
            let age = now - r.t;
            let a = if age < 7.5 {
                1.
            } else {
                1. - (age - 7.5) / 1.5
            };
            let slide = ((age / 0.18).min(1.) - 1.) * -40.;
            feed_row(ui, r, vec2(1424. + slide, 74. + k as f32 * 40.), a);
        }
        if let Some(b) = self.juice.banners.first() {
            let t = now - b.t;
            let pop = if t < 0.16 { 0.7 + t / 0.16 * 0.3 } else { 1. };
            let a = if t < 2.1 {
                1.
            } else {
                (1. - (t - 2.1) / 0.5).max(0.)
            };
            let c = TEAM[b.team];
            let w = 470. * pop;
            let r = Rect::new(720. - w / 2., 132., w, 74. * pop);
            draw_rectangle(r.x, r.y, r.w, r.h, INK.with_alpha(0.88 * a));
            draw_rectangle(r.x, r.y, r.w, 3., c.with_alpha(a));
            draw_rectangle(r.x, r.bottom() - 3., r.w, 3., c.with_alpha(a));
            diamond(vec2(r.x, r.center().y), 9. * pop, c.with_alpha(a));
            diamond(vec2(r.right(), r.center().y), 9. * pop, c.with_alpha(a));
            ui.title(
                &b.title,
                720.,
                r.y + 42. * pop,
                34. * pop,
                icons::lighten(c, 0.35).with_alpha(a),
            );
            ui.mid(
                &b.sub,
                720.,
                r.y + 64. * pop,
                16. * pop,
                LIGHT.with_alpha(a),
            );
        }
    }

    fn closing_frame(&self, ui: &Ui) {
        let t = self.ending;
        // white flash as the core goes, then letterbox bars slide in
        let flash = (1. - t / 0.35).max(0.);
        if flash > 0. {
            draw_rectangle(0., 0., 1440., 900., Color::new(1., 0.97, 0.9, 0.55 * flash));
        }
        let bars = ((t - 0.2) / 0.6).clamp(0., 1.);
        let h = 86. * (1. - (1. - bars).powi(3));
        draw_rectangle(0., 0., 1440., h, BLACK.with_alpha(0.92));
        draw_rectangle(0., 900. - h, 1440., h, BLACK.with_alpha(0.92));
        let a = ((t - 1.5) / 0.6).clamp(0., 1.);
        if a > 0. {
            if let Some(w) = self.g.winner {
                let won = w == self.g.units[0].team;
                let c = TEAM[w];
                let grow = 0.9 + 0.1 * a;
                ui.title(
                    if won { "Victory" } else { "Defeat" },
                    720.,
                    470.,
                    92. * grow,
                    (if won {
                        GOLD
                    } else {
                        icons::lighten(TEAM[1], 0.2)
                    })
                    .with_alpha(a),
                );
                ui.mid(
                    &format!("The {} core has fallen", ["Dawn", "Dusk"][1 - w]),
                    720.,
                    520.,
                    24.,
                    LIGHT.with_alpha(a),
                );
                draw_rectangle(720. - 180. * a, 540., 360. * a, 2., c.with_alpha(a));
            }
        }
    }
}

fn who_icon(who: Who, team: usize, r: Rect) {
    let c = TEAM[team];
    draw_rectangle(r.x - 2., r.y - 2., r.w + 4., r.h + 4., c);
    draw_rectangle(r.x, r.y, r.w, r.h, INK);
    match who {
        Who::Hero(h) => {
            if !sprites::bust(h, r) {
                portrait(h, r.center(), r.w / 104.);
            }
        }
        Who::Tower => {
            let p = r.center();
            draw_rectangle(p.x - 5., p.y - 8., 10., 18., icons::lighten(c, 0.2));
            draw_triangle(p + vec2(-9., -8.), p + vec2(9., -8.), p + vec2(0., -17.), c);
            draw_circle(p.x, p.y - 2., 3., WHITE);
        }
        Who::Creeps => {
            for k in 0..3 {
                let p = r.center() + vec2(-8. + 8. * k as f32, 4. - (k % 2) as f32 * 6.);
                draw_circle(p.x, p.y - 5., 4.5, icons::lighten(c, 0.2));
                draw_triangle(p + vec2(-6., 8.), p + vec2(6., 8.), p + vec2(0., -2.), c);
            }
        }
        Who::Boss => {
            // a horned teal head
            let p = r.center();
            let teal = Color::from_rgba(96, 196, 200, 255);
            draw_triangle(
                p + vec2(-11., -2.),
                p + vec2(-6., -6.),
                p + vec2(-13., -13.),
                LIGHT,
            );
            draw_triangle(
                p + vec2(11., -2.),
                p + vec2(6., -6.),
                p + vec2(13., -13.),
                LIGHT,
            );
            draw_circle(p.x, p.y + 2., 9., teal);
            draw_circle(p.x - 3.5, p.y, 1.8, INK);
            draw_circle(p.x + 3.5, p.y, 1.8, INK);
        }
        Who::Nobody => {
            diamond(r.center(), 8., c);
        }
    }
}

/// One kill-feed row, right-aligned at `right`.
fn feed_row(ui: &Ui, r: &Row, right: Vec2, a: f32) {
    if a <= 0. {
        return;
    }
    let w = 214.;
    let x = right.x - w;
    let y = right.y;
    draw_rectangle(x, y, w, 36., INK.with_alpha(0.86 * a));
    draw_rectangle(x, y, 3., 36., TEAM[r.k_team].with_alpha(a));
    let icon =
        |who: Who, team: usize, at: f32| who_icon(who, team, Rect::new(at, y + 4., 28., 28.));
    if r.victim == Who::Boss {
        icon(Who::Boss, r.v_team, right.x - 34.);
        if r.killer != Who::Nobody {
            icon(r.killer, r.k_team, x + 10.);
        }
        ui.fit(
            &format!("{} slew Tharvok", ["Dawn", "Dusk"][r.k_team.min(1)]),
            x + 48.,
            y + 23.,
            15.,
            LIGHT.with_alpha(a),
            128.,
        );
        return;
    }
    if r.victim == Who::Tower {
        icon(Who::Tower, r.v_team, right.x - 34.);
        ui.fit(
            &format!("{} took a tower", ["Dawn", "Dusk"][r.k_team]),
            x + 84.,
            y + 23.,
            15.,
            LIGHT.with_alpha(a),
            150.,
        );
        return;
    }
    if r.killer != Who::Nobody {
        icon(r.killer, r.k_team, x + 10.);
    }
    if r.assists > 0 {
        ui.text(
            &format!("+{}", r.assists),
            x + 44.,
            y + 24.,
            14.,
            SOFT.with_alpha(a),
        );
    }
    // crossed blades
    let c = vec2(x + 107., y + 18.);
    let blade = GOLD.with_alpha(a);
    draw_line(c.x - 12., c.y + 9., c.x + 10., c.y - 9., 2.5, blade);
    draw_line(c.x - 10., c.y - 9., c.x + 12., c.y + 9., 2.5, blade);
    draw_circle(c.x - 12., c.y + 9., 2.5, blade);
    draw_circle(c.x + 12., c.y + 9., 2.5, blade);
    if let Who::Hero(h) = r.victim {
        ui.fit(HEROES[h], x + 158., y + 23., 15., LIGHT.with_alpha(a), 70.);
    }
    icon(r.victim, r.v_team, right.x - 34.);
    if r.victim != Who::Tower {
        // a red slash over the fallen hero
        draw_line(
            right.x - 36.,
            y + 32.,
            right.x - 4.,
            y + 4.,
            2.,
            BLOOD_C.with_alpha(0.8 * a),
        );
    }
}

/// A unit's death: soul wisps for heroes, dust for creeps, rubble for towers.
fn burst(b: &Burst, t: f32) {
    let fade = (1. - t).max(0.);
    let p = b.at;
    let c = TEAM[b.team];
    match b.kind {
        Kind::Hero(_) => {
            let r = 30. + 90. * t.sqrt();
            draw_ellipse(p.x, p.y, r, r * 0.42, 0., c.with_alpha(0.2 * fade));
            draw_ellipse_lines(
                p.x,
                p.y,
                r,
                r * 0.42,
                0.,
                4. * fade + 1.,
                icons::lighten(c, 0.4).with_alpha(fade),
            );
            for k in 0..10 {
                let a = k as f32 * 0.628 + noise(k) * 0.5;
                let q = p + Vec2::from_angle(a) * vec2(28., 12.) * (1. + t)
                    - vec2(0., 40. + 150. * t * (0.6 + 0.4 * noise(k + 4)));
                draw_circle(
                    q.x,
                    q.y,
                    6. * fade + 1.,
                    icons::lighten(c, 0.55).with_alpha(fade * 0.9),
                );
            }
            let q = p - vec2(0., 70. + 120. * t);
            draw_circle(q.x, q.y, 16. * fade, WHITE.with_alpha(0.5 * fade));
        }
        Kind::Tower | Kind::Core => {
            let r = 60. + 170. * t.sqrt();
            draw_circle(
                p.x,
                p.y - 40.,
                r * 0.6,
                Color::new(1., 0.8, 0.5, 0.35 * fade * fade),
            );
            draw_ellipse_lines(
                p.x,
                p.y,
                r,
                r * 0.45,
                0.,
                8. * fade + 1.,
                STONE_C.with_alpha(fade),
            );
            for k in 0..18 {
                let a = k as f32 * 0.349 + noise(k);
                let fly = t * (180. + 120. * noise(k + 2));
                let q = p + Vec2::from_angle(a) * vec2(fly, fly * 0.45)
                    - vec2(0., 60. + 200. * t * (1. - t));
                draw_poly(
                    q.x,
                    q.y,
                    5,
                    9. * fade + 2.,
                    a * 50.,
                    STONE_C.with_alpha(fade),
                );
            }
        }
        _ => {
            if t > 0.6 {
                return;
            }
            let f = 1. - t / 0.6;
            for k in 0..6 {
                let a = k as f32 * 1.047 + noise(k + b.team);
                let q = p + Vec2::from_angle(a) * vec2(20., 9.) * (1. + 2. * t)
                    - vec2(0., 12. + 30. * t);
                draw_circle(q.x, q.y, 6. * f, Color::new(0.75, 0.7, 0.6, 0.45 * f));
            }
        }
    }
}

/// The fallen core: waves of explosions and a pillar of light for its first seconds.
fn core_blast(at: Vec2, t: f32) {
    let p = at - vec2(0., 80.);
    // ground shockwave
    if t < 1.6 {
        let u = t / 1.6;
        let r = 40. + 520. * u.sqrt();
        let a = 1. - u;
        draw_ellipse_lines(
            at.x,
            at.y,
            r,
            r * 0.55,
            0.,
            10. * a + 2.,
            Color::new(1., 0.86, 0.55, 0.75 * a),
        );
        draw_ellipse_lines(
            at.x,
            at.y,
            r * 0.8,
            r * 0.44,
            0.,
            4. * a + 1.,
            Color::new(1., 1., 0.9, 0.5 * a),
        );
    }
    if t < 1.2 {
        let f = 1. - t / 1.2;
        let w = 70. * f;
        draw_rectangle(
            p.x - w / 2.,
            p.y - 900.,
            w,
            900.,
            Color::new(1., 0.95, 0.8, 0.35 * f),
        );
        draw_circle(
            p.x,
            p.y,
            120. * (1. - f) + 40.,
            Color::new(1., 0.9, 0.6, 0.45 * f),
        );
    }
    for k in 0..14 {
        let start = k as f32 * 0.17;
        let life = 0.7;
        let u = (t - start) / life;
        if !(0. ..1.).contains(&u) {
            continue;
        }
        let q = at + vec2((noise(k) - 0.5) * 260., (noise(k + 7) - 0.5) * 110. - 60.);
        let r = 26. + 60. * u.sqrt() * (0.6 + 0.6 * noise(k + 3));
        let fade = 1. - u;
        draw_circle(q.x, q.y, r, FIRE_C.with_alpha(0.4 * fade));
        draw_circle(q.x, q.y, r * 0.6, EMBER_C.with_alpha(0.6 * fade));
        draw_circle(q.x, q.y, r * 0.25, WHITE.with_alpha(0.8 * fade));
        for j in 0..5 {
            let a = j as f32 * 1.257 + noise(k + j);
            let s = q + Vec2::from_angle(a) * r * (1. + u);
            draw_circle(s.x, s.y - 30. * u, 4. * fade, EMBER_C.with_alpha(fade));
        }
    }
    let smoke = ((t - 0.6) / 4.).clamp(0., 1.);
    if smoke > 0. {
        for k in 0..9 {
            let a = k as f32 * 0.7 + noise(k + 11);
            let q = at + Vec2::from_angle(a) * vec2(90., 40.)
                - vec2(0., 50. + 140. * smoke * (0.5 + noise(k)));
            draw_circle(
                q.x,
                q.y,
                40. + 50. * smoke,
                Color::new(0.16, 0.15, 0.17, 0.35 * (1. - smoke)),
            );
        }
    }
}
