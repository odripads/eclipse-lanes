//! Spell visuals (bursts, lasting zones, missiles) and status marks on units.
use super::*;


pub(super) const STUN_C: Color = color_u8!(255, 222, 96, 255);
pub(super) const ROOT_C: Color = color_u8!(122, 204, 92, 255);
pub(super) const SILENCE_C: Color = color_u8!(194, 126, 255, 255);
pub(super) const SLOW_C: Color = color_u8!(150, 186, 255, 255);
pub(super) const POISON_C: Color = color_u8!(150, 232, 96, 255);
pub(super) const FIRE_C: Color = color_u8!(255, 132, 48, 255);
pub(super) const EMBER_C: Color = color_u8!(255, 214, 120, 255);
pub(super) const BLOOD_C: Color = color_u8!(236, 58, 58, 255);
pub(super) const STONE_C: Color = color_u8!(178, 142, 104, 255);
pub(super) const FROST_C: Color = color_u8!(176, 228, 255, 255);
pub(super) const SOUL_C: Color = color_u8!(112, 236, 204, 255);
pub(super) const SMOKE_C: Color = color_u8!(96, 84, 120, 255);
/// Yselle's glass (as `GLASS_C` in the Godot client's defs.gd).
pub(super) const GLASS_C: Color = color_u8!(255, 168, 210, 255);

/// A pane of Yselle's glass along `a`–`b`: tinted fill, leaded edges, a glint.
fn glass_pane(a: Vec2, b: Vec2, time: f32, fade: f32) {
    let rise = vec2(0., -46.);
    let d = b - a;
    draw_triangle(a, b, b + rise, GLASS_C.with_alpha(0.28 * fade));
    draw_triangle(a, b + rise, a + rise, GLASS_C.with_alpha(0.28 * fade));
    line(a, b, 3., GLASS_C.with_alpha(0.85 * fade));
    line(a + rise, b + rise, 2., LIGHT.with_alpha(0.6 * fade));
    let n = (d.length() / 60.).ceil().max(1.) as usize;
    for k in 0..=n {
        let q = a + d * (k as f32 / n as f32);
        line(q, q + rise, 2., Color::from_rgba(70, 52, 64, (200. * fade) as u8));
    }
    let f = (time * 0.6 + a.x * 0.001).fract();
    let q = a.lerp(b, f) + rise * 0.5;
    draw_circle(q.x, q.y, 4., LIGHT.with_alpha(0.8 * fade));
}

/// Stable pseudo-random number in 0..1 for decoration `k`.
pub(super) fn noise(k: usize) -> f32 {
    ((k as f32 * 12.9898 + 4.1).sin() * 43_758.547)
        .fract()
        .abs()
}

pub(super) fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}

/// Arc of a circle around `p` from angle `from`, sweeping `sweep` radians.
pub(super) fn arc(p: Vec2, r: f32, from: f32, sweep: f32, w: f32, c: Color) {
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

pub(super) fn flame(p: Vec2, h: f32, t: f32, alpha: f32) {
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

pub(super) fn star(p: Vec2, r: f32, c: Color) {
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
        24 if e.from.distance(to) > 1. => {
            // glass rising along a wall
            let rise = vec2(0., -46. * t.sqrt());
            line(e.from, to, 4., GLASS_C.with_alpha(fade));
            line(e.from + rise, to + rise, 3., LIGHT.with_alpha(fade));
            for k in 0..8 {
                let q = e.from.lerp(to, (k as f32 + noise(k)) / 8.) + rise;
                draw_circle(q.x, q.y - 10. * t, 4. * fade + 1., GLASS_C.with_alpha(fade));
            }
        }
        24 => {
            // glass shards bursting outward
            let rr = r * (0.4 + 0.6 * t.sqrt());
            draw_circle(to.x, to.y, rr, GLASS_C.with_alpha(0.14 * fade));
            draw_circle_lines(to.x, to.y, rr, 3., GLASS_C.with_alpha(fade));
            for k in 0..10 {
                let a = k as f32 * 0.628 + noise(k);
                let p = to + Vec2::from_angle(a) * rr * (0.6 + 0.4 * noise(k + 5));
                let d = Vec2::from_angle(a) * 9.;
                draw_triangle(p + d, p + d.perp() * 0.4, p - d.perp() * 0.4, GLASS_C.with_alpha(fade));
            }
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
        self.shrine_ground();
        for (zi, z) in g.inner.zones.iter().enumerate() {
            // fog of war: an enemy's area only where Dawn sees it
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
                20 if g.hero_of(z.src) == Some(12) => {
                    // Refraction: a prism field that slows and lays enemies open
                    draw_circle(p.x, p.y, z.r, GLASS_C.with_alpha(0.1 * fade));
                    arc(p, z.r, time * 0.5, std::f32::consts::TAU, 3., GLASS_C.with_alpha(0.6 * fade));
                    for k in 0..6 {
                        let a = time * 0.4 + k as f32 * 1.047;
                        let q = p + Vec2::from_angle(a) * z.r * 0.6 - vec2(0., 30.);
                        draw_poly_lines(q.x, q.y, 3, 12., a.to_degrees(), 2., LIGHT.with_alpha(0.7 * fade));
                    }
                }
                24 => glass_pane(z.pos, z.to, time, fade),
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
                std::f32::consts::TAU * (ex.mark / 4.).min(1.),
                3.,
                BLOOD_C.with_alpha(0.7),
            );
        }
        if ex.frail > 0. {
            // Refraction: glass shards circling a body that takes more damage
            for k in 0..3 {
                let a = g.time * 2. + k as f32 * 2.094;
                let q = head + vec2(0., 12.) + Vec2::from_angle(a) * vec2(24., 7.);
                draw_poly_lines(q.x, q.y, 3, 6., a.to_degrees(), 2., GLASS_C);
            }
        }
        if ex.cleave > 0. {
            // Unbound Edge: a sweeping ember arc around the cleaving glaive
            arc(v.pos - vec2(0., 40.), 36., g.time * 6., 2.2, 3., EMBER_C.with_alpha(0.8));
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
    pub(super) fn status_chips(&self, ui: &Ui) {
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
        add(ex.mark > 0., format!("Bound {:.1}", ex.mark), BLOOD_C);
        add(ex.shield > 0., format!("Shield {:.0}", ex.shield), SKYBLUE);
        add(ex.haste > 0., format!("Haste {:.1}", ex.haste), GOLD);
        add(ex.armor_t > 0., format!("Armour +{:.0}", ex.armor), STONE_C);
        add(ex.invis > 0., format!("Hidden {:.1}", ex.invis), SILENCE_C);
        add(ex.venom > 0., format!("Venom {:.1}", ex.venom), POISON_C);
        add(ex.frenzy > 0., format!("Frenzy {:.1}", ex.frenzy), BLOOD_C);
        add(ex.rage > 0., format!("Red Tempest {:.1}", ex.rage), BLOOD_C);
        add(ex.spin > 0., format!("Whirlwind {:.1}", ex.spin), LIGHT);
        add(ex.frail > 0., format!("Refracted {:.1}", ex.frail), GLASS_C);
        add(ex.cleave > 0., format!("Unbound {:.1}", ex.cleave), EMBER_C);
        let edge = g.edge_damage(0);
        add(edge > 0., format!("Edge {:.0} +{:.0}", ex.edge, edge), EMBER_C);
        // the Gloamwell's Favor: ours, and a warning while the enemy carries it
        let team = g.units[0].team;
        let favor = g.inner.shrine.favor;
        add(favor[team] > 0., format!("Favor {:.0}s", favor[team].ceil()), SHRINE_C);
        add(
            favor[1 - team] > 0.,
            format!("{} Favor {:.0}s", ["Dawn", "Dusk"][1 - team], favor[1 - team].ceil()),
            TEAM[1 - team],
        );
        // Tharvok's relics: the Tide Ember until it fades, the Deep Pearls (V) and a heal
        let ember = ex.ember - g.time;
        add(
            ember > 0.,
            format!("Tide Ember {}:{:02}", ember as u32 / 60, ember as u32 % 60),
            TIDE_C,
        );
        add(
            ex.pearls > 0,
            format!("Deep Pearl{}  V", if ex.pearls > 1 { format!(" ×{}", ex.pearls) } else { String::new() }),
            PEARL_C,
        );
        add(ex.pearl_t > 0., format!("Pearl heal {:.1}", ex.pearl_t), PEARL_C);
        for (k, (s, c)) in chips.iter().take(8).enumerate() {
            let r = Rect::new(
                360. + (k % 4) as f32 * 109.,
                730. - (k / 4) as f32 * 31.,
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
