//! Basic-attack visuals: projectiles in flight and impact sparks.
use crate::ui::TEAM;
use eclipse_lanes::contract::Kind;
use eclipse_lanes::sim::Projectile;
use macroquad::prelude::*;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255., g as f32 / 255., b as f32 / 255., 1.)
}

/// Height above the ground a projectile flies at, given the distance it still has to go.
fn lift(p: &Projectile) -> f32 {
    let left = p.pos.distance(p.target_pos);
    match p.kind {
        // tower bolts start at the crystal and dive onto the target
        Kind::Tower | Kind::Core => 34. + (left / 520.).min(1.) * 88.,
        _ => 40.,
    }
}

/// Soft glow: stacked translucent discs.
fn glow(at: Vec2, r: f32, c: Color) {
    for (k, a) in [(1.0, 0.10), (0.7, 0.16), (0.45, 0.28)] {
        draw_circle(at.x, at.y, r * k, c.with_alpha(a));
    }
}

/// Glowing orb with a tapering trail, used by casters, creeps and structures.
fn orb(at: Vec2, dir: Vec2, r: f32, core: Color, halo: Color, trail: f32, time: f32) {
    for k in 1..=7 {
        let f = k as f32 / 7.;
        let q = at - dir * trail * f + dir.perp() * (time * 31. + f * 9.).sin() * 2.5 * f;
        draw_circle(
            q.x,
            q.y,
            r * (1. - f * 0.8),
            halo.with_alpha(0.42 * (1. - f)),
        );
    }
    glow(at, r * 2.6, halo);
    draw_circle(at.x, at.y, r, core);
    draw_circle(
        at.x - r * 0.25,
        at.y - r * 0.25,
        r * 0.45,
        WHITE.with_alpha(0.85),
    );
}

/// Arrow seen from the camera angle: shaft, head and fletching.
fn arrow(at: Vec2, dir: Vec2) {
    let n = dir.perp();
    let tail = at - dir * 30.;
    // faint wind streak
    let s = tail - dir * 26.;
    draw_line(s.x, s.y, tail.x, tail.y, 2., WHITE.with_alpha(0.22));
    draw_line(tail.x, tail.y, at.x, at.y, 2.6, rgb(122, 86, 52));
    let h = at + dir * 9.;
    draw_triangle(h, at + n * 4.5, at - n * 4.5, rgb(215, 222, 228));
    for side in [1., -1.] {
        let a = tail + dir * 7.;
        let b = tail - dir * 2. + n * side * 5.5;
        draw_triangle(a, tail, b, rgb(240, 236, 220));
    }
}

/// Spinning iron shot with a smoke trail.
fn cannonball(at: Vec2, dir: Vec2) {
    for k in 1..=6 {
        let q = at - dir * k as f32 * 7.;
        draw_circle(
            q.x,
            q.y,
            3. + k as f32 * 1.2,
            Color::new(0.75, 0.73, 0.7, 0.22 - k as f32 * 0.03),
        );
    }
    draw_circle(at.x, at.y, 6.5, rgb(52, 54, 60));
    draw_circle(at.x - 2., at.y - 2., 2.4, rgb(150, 152, 160));
}

pub fn projectile(p: &Projectile, time: f32) {
    let dir = (p.target_pos - p.pos).normalize_or(Vec2::X);
    let at = p.pos - vec2(0., lift(p));
    // ground shadow sells the height
    draw_ellipse(p.pos.x, p.pos.y, 7., 3., 0., Color::new(0., 0., 0., 0.28));
    let team = TEAM[p.team];
    match p.kind {
        Kind::Hero(0) => arrow(at, dir),
        Kind::Hero(2) => orb(
            at,
            dir,
            6.5,
            rgb(214, 236, 255),
            rgb(120, 170, 255),
            34.,
            time,
        ),
        Kind::Hero(5) => orb(
            at,
            dir,
            7.,
            rgb(255, 226, 140),
            rgb(255, 110, 30),
            40.,
            time,
        ),
        Kind::Hero(8) => orb(
            at,
            dir,
            6.5,
            rgb(210, 255, 200),
            rgb(90, 210, 120),
            36.,
            time,
        ),
        Kind::Hero(9) => cannonball(at, dir),
        Kind::Tower | Kind::Core => {
            orb(at, dir, 8.5, rgb(255, 244, 205), team, 52., time);
        }
        _ => orb(
            at,
            dir,
            5.,
            team.with_alpha(1.).lerp_white(0.55),
            team,
            24.,
            time,
        ),
    }
}

trait LerpWhite {
    fn lerp_white(self, t: f32) -> Color;
}

impl LerpWhite for Color {
    fn lerp_white(self, t: f32) -> Color {
        Color::new(
            self.r + (1. - self.r) * t,
            self.g + (1. - self.g) * t,
            self.b + (1. - self.b) * t,
            self.a,
        )
    }
}

/// A basic attack connects. `t` runs 0 → 1 over the spark's life.
pub fn impact(at: Vec2, dir: Vec2, melee: bool, t: f32) {
    if !(0. ..1.).contains(&t) {
        return;
    }
    let at = at - vec2(0., 34.);
    let fade = 1. - t;
    if melee {
        // a bright arc across the blow, plus a few chips flying on
        let n = dir.perp();
        let r = 18. + t * 14.;
        let mut prev = at + n * r;
        for k in 1..=8 {
            let a = -1. + k as f32 * 0.25;
            let q = at + (n * a.cos() - dir * a.sin() * 0.6) * r * (1. - (a * 0.9).abs() * 0.25);
            let q = at + (q - at).rotate(Vec2::from_angle(-0.6));
            draw_line(
                prev.x,
                prev.y,
                q.x,
                q.y,
                4. * fade,
                WHITE.with_alpha(0.85 * fade),
            );
            prev = q;
        }
        for k in 0..4 {
            let d = Vec2::from_angle(dir.to_angle() + (k as f32 - 1.5) * 0.45);
            let q = at + d * (8. + t * 34.);
            draw_circle(q.x, q.y, 2.6 * fade, rgb(255, 230, 170).with_alpha(fade));
        }
    } else {
        let r = 6. + t * 20.;
        draw_circle(at.x, at.y, r, Color::new(1., 0.95, 0.8, 0.22 * fade));
        draw_circle_lines(at.x, at.y, r, 2.5, Color::new(1., 1., 1., 0.7 * fade));
        for k in 0..5 {
            let d = Vec2::from_angle(dir.to_angle() + (k as f32 - 2.) * 0.55);
            let q = at + d * (4. + t * 26.);
            draw_circle(q.x, q.y, 2. * fade, Color::new(1., 0.9, 0.6, fade));
        }
    }
}
