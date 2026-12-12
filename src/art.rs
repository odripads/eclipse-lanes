use crate::contract::*;
use macroquad::prelude::*;

const MAP: f32 = 3200.0;
const SQRT2: f32 = 1.414_213_5;

fn col(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}
fn translucent(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}
fn team_col(team: usize) -> Color {
    if team == 0 {
        col(33, 205, 190)
    } else {
        col(238, 77, 86)
    }
}
fn team_dark(team: usize) -> Color {
    if team == 0 {
        col(12, 91, 91)
    } else {
        col(116, 28, 46)
    }
}
fn hash(x: i32, y: i32, salt: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca6b)
        ^ salt.wrapping_mul(0xc2b2_ae35);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846c_a68b);
    n ^= n >> 16;
    (n & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}
fn visible(center: Vec2, p: Vec2, margin: f32) -> bool {
    p.x > center.x - 1200.0 - margin
        && p.x < center.x + 1200.0 + margin
        && p.y > center.y - 780.0 - margin
        && p.y < center.y + 780.0 + margin
}
fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}
fn lane_distance(p: Vec2) -> f32 {
    let mut best = MAP;
    for lane in LANES {
        for pair in lane.windows(2) {
            best = best.min(segment_distance(p, pair[0], pair[1]));
        }
    }
    best
}
fn quad(center: Vec2, along: Vec2, length: f32, width: f32, color: Color) {
    let a = along * (length * 0.5);
    let b = vec2(-along.y, along.x) * (width * 0.5);
    draw_triangle(center - a - b, center + a - b, center + a + b, color);
    draw_triangle(center - a - b, center + a + b, center - a + b, color);
}
fn stroke_path(points: &[Vec2], width: f32, color: Color) {
    for pair in points.windows(2) {
        draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, width, color);
    }
    for &p in points {
        draw_circle(p.x, p.y, width * 0.5, color);
    }
}
fn diamond(p: Vec2, rx: f32, ry: f32, color: Color) {
    draw_triangle(
        p + vec2(-rx, 0.0),
        p + vec2(0.0, -ry),
        p + vec2(rx, 0.0),
        color,
    );
    draw_triangle(
        p + vec2(-rx, 0.0),
        p + vec2(rx, 0.0),
        p + vec2(0.0, ry),
        color,
    );
}

fn grass_tile(p: Vec2, ix: i32, iy: i32) {
    let n = hash(ix, iy, 1);
    let base = if n > 0.52 {
        rgba(90, 128, 67, 46)
    } else {
        rgba(32, 78, 54, 38)
    };
    draw_ellipse(p.x, p.y, 75.0 + n * 45.0, 42.0 + n * 30.0, n * 3.0, base);
    for j in 0..5 {
        let rx = hash(ix * 11 + j, iy, 8);
        let ry = hash(ix, iy * 13 + j, 9);
        let q = p + vec2((rx - 0.5) * 112.0, (ry - 0.5) * 92.0);
        let lean = (hash(ix + j, iy - j, 10) - 0.5) * 7.0;
        let green = if j % 2 == 0 {
            col(91, 133, 67)
        } else {
            col(52, 103, 58)
        };
        draw_line(q.x, q.y, q.x + lean, q.y - 7.0 - rx * 6.0, 1.5, green);
        draw_line(
            q.x + 2.0,
            q.y,
            q.x + 4.0 - lean * 0.3,
            q.y - 5.0,
            1.0,
            green,
        );
    }
}
fn flower(p: Vec2, seed: i32) {
    let hue = hash(seed, 4, 28);
    let petal = if hue < 0.34 {
        col(244, 211, 110)
    } else if hue < 0.67 {
        col(197, 176, 235)
    } else {
        col(231, 235, 211)
    };
    draw_line(p.x, p.y + 4.0, p.x, p.y - 2.0, 1.2, col(43, 91, 52));
    for i in 0..4 {
        let a = i as f32 * std::f32::consts::FRAC_PI_2;
        draw_circle(p.x + a.cos() * 2.4, p.y - 3.0 + a.sin() * 2.0, 2.0, petal);
    }
    draw_circle(p.x, p.y - 3.0, 1.4, col(238, 172, 65));
}
fn rock(p: Vec2, size: f32, seed: i32) {
    draw_ellipse(
        p.x + size * 0.25,
        p.y + size * 0.26,
        size * 0.8,
        size * 0.35,
        0.0,
        rgba(20, 37, 33, 85),
    );
    let tint = hash(seed, 2, 19);
    let stone = if tint > 0.5 {
        col(106, 117, 101)
    } else {
        col(91, 108, 99)
    };
    draw_triangle(
        p + vec2(-size, 0.0),
        p + vec2(-size * 0.55, -size * 0.72),
        p + vec2(size * 0.5, -size * 0.58),
        stone,
    );
    draw_triangle(
        p + vec2(-size, 0.0),
        p + vec2(size * 0.5, -size * 0.58),
        p + vec2(size, size * 0.12),
        col(69, 84, 78),
    );
    draw_triangle(
        p + vec2(-size, 0.0),
        p + vec2(size, size * 0.12),
        p + vec2(-size * 0.25, size * 0.35),
        col(61, 77, 69),
    );
    draw_line(
        p.x - size * 0.53,
        p.y - size * 0.68,
        p.x + size * 0.47,
        p.y - size * 0.55,
        1.5,
        col(145, 151, 124),
    );
    draw_line(
        p.x - size * 0.5,
        p.y - size * 0.52,
        p.x - size * 0.12,
        p.y - size * 0.56,
        2.2,
        col(89, 126, 72),
    );
}
fn conifer(p: Vec2, size: f32, seed: i32) {
    let sway = (hash(seed, 7, 21) - 0.5) * 4.0;
    draw_ellipse(
        p.x + 10.0,
        p.y + 5.0,
        size * 0.58,
        size * 0.22,
        0.2,
        rgba(19, 40, 32, 100),
    );
    draw_rectangle(
        p.x - 3.0 * size / 50.0,
        p.y - size * 0.47,
        6.0 * size / 50.0,
        size * 0.5,
        col(73, 62, 43),
    );
    draw_rectangle(
        p.x - 2.0,
        p.y - size * 0.45,
        1.5,
        size * 0.43,
        col(112, 87, 51),
    );
    let dark = col(22, 67, 54);
    let mid = col(30, 86, 61);
    let light = col(48, 108, 68);
    for i in 0..3 {
        let y = p.y - size * (0.25 + i as f32 * 0.22);
        let w = size * (0.58 - i as f32 * 0.12);
        let h = size * 0.55;
        draw_triangle(
            vec2(p.x - w, y),
            vec2(p.x + sway, y - h),
            vec2(p.x + w, y),
            dark,
        );
        draw_triangle(
            vec2(p.x + sway, y - h),
            vec2(p.x + w, y),
            vec2(p.x + sway * 0.3, y - h * 0.1),
            mid,
        );
        draw_triangle(
            vec2(p.x + sway, y - h),
            vec2(p.x - w * 0.64, y - h * 0.12),
            vec2(p.x + sway * 0.3, y - h * 0.1),
            light,
        );
    }
    draw_circle(p.x + sway, p.y - size * 1.24, 1.7, col(107, 139, 76));
}
fn cliff_piece(p: Vec2, seed: i32) {
    let s = 43.0 + hash(seed, 0, 90) * 20.0;
    draw_ellipse(
        p.x + 9.0,
        p.y + 15.0,
        s * 0.85,
        s * 0.25,
        0.0,
        rgba(17, 33, 30, 100),
    );
    draw_triangle(
        p + vec2(-s, -15.0),
        p + vec2(-s * 0.55, -s),
        p + vec2(s * 0.65, -s * 0.82),
        col(109, 117, 98),
    );
    draw_triangle(
        p + vec2(-s, -15.0),
        p + vec2(s * 0.65, -s * 0.82),
        p + vec2(s, 8.0),
        col(67, 77, 70),
    );
    draw_triangle(
        p + vec2(-s, -15.0),
        p + vec2(s, 8.0),
        p + vec2(-s * 0.7, 18.0),
        col(54, 68, 61),
    );
    draw_line(
        p.x - s * 0.56,
        p.y - s * 0.92,
        p.x + s * 0.58,
        p.y - s * 0.77,
        4.0,
        col(77, 113, 65),
    );
    draw_line(
        p.x - s * 0.25,
        p.y - s * 0.72,
        p.x - s * 0.05,
        p.y - 3.0,
        2.0,
        col(48, 61, 57),
    );
}

fn paths(center: Vec2) {
    for (li, lane) in LANES.iter().enumerate() {
        stroke_path(lane, 91.0, rgba(37, 49, 39, 115));
        stroke_path(lane, 81.0, col(135, 126, 94));
        stroke_path(lane, 72.0, col(177, 164, 123));
        stroke_path(lane, 58.0, col(190, 177, 135));
        for si in 0..lane.len() - 1 {
            let a = lane[si];
            let b = lane[si + 1];
            let d = (b - a).normalize();
            let side = vec2(-d.y, d.x);
            let len = a.distance(b);
            let steps = (len / 43.0) as i32;
            for j in 0..steps {
                let t = (j as f32 + 0.45) / steps as f32;
                let p = a.lerp(b, t);
                if !visible(center, p, 40.0) {
                    continue;
                }
                let n = hash(li as i32 * 31 + si as i32, j, 52);
                let q = p + side * ((n - 0.5) * 43.0);
                let shade = if n > 0.5 {
                    rgba(110, 105, 81, 80)
                } else {
                    rgba(232, 215, 164, 95)
                };
                quad(q, d, 13.0 + n * 14.0, 1.4, shade);
                if j % 3 == 0 {
                    draw_circle(
                        q.x + side.x * 6.0,
                        q.y + side.y * 6.0,
                        1.5 + n * 1.5,
                        rgba(91, 96, 72, 100),
                    );
                }
            }
        }
    }
}
fn river(center: Vec2, time: f32) {
    let points = [
        vec2(-80.0, -80.0),
        vec2(340.0, 340.0),
        vec2(790.0, 730.0),
        vec2(1180.0, 1240.0),
        vec2(1600.0, 1600.0),
        vec2(1980.0, 1930.0),
        vec2(2440.0, 2380.0),
        vec2(2860.0, 2860.0),
        vec2(3280.0, 3280.0),
    ];
    stroke_path(&points, 166.0, rgba(35, 53, 43, 150));
    stroke_path(&points, 154.0, col(104, 123, 93));
    stroke_path(&points, 142.0, col(39, 105, 111));
    stroke_path(&points, 126.0, col(35, 129, 148));
    stroke_path(&points, 94.0, col(42, 143, 163));
    for i in 0..44 {
        let t = i as f32 * 78.0 + (time * 20.0) % 78.0;
        let bend = (t * 0.004).sin() * 35.0;
        let p = vec2(t + bend, t - bend);
        if !visible(center, p, 50.0) {
            continue;
        }
        let offset = (hash(i, 3, 70) - 0.5) * 82.0;
        let q = p + vec2(offset, -offset);
        let alpha = 45 + (hash(i, 4, 71) * 55.0) as u8;
        draw_line(
            q.x - 8.0,
            q.y + 8.0,
            q.x + 14.0,
            q.y - 14.0,
            2.0,
            rgba(156, 225, 218, alpha),
        );
        if i % 3 == 0 {
            draw_line(
                q.x - 2.0,
                q.y + 8.0,
                q.x + 9.0,
                q.y - 3.0,
                1.0,
                rgba(208, 240, 224, 85),
            );
        }
    }
    for &p in &[
        vec2(340.0, 340.0),
        vec2(1600.0, 1600.0),
        vec2(2860.0, 2860.0),
    ] {
        if visible(center, p, 150.0) {
            bridge(p);
        }
    }
}
fn bridge(p: Vec2) {
    let d = vec2(SQRT2 * 0.5, -SQRT2 * 0.5);
    let side = vec2(-d.y, d.x);
    quad(p + vec2(8.0, 12.0), d, 205.0, 119.0, rgba(22, 43, 42, 120));
    quad(p, d, 202.0, 112.0, col(93, 91, 77));
    quad(p, d, 192.0, 96.0, col(157, 148, 115));
    for i in -5..=5 {
        let q = p + d * (i as f32 * 17.0);
        quad(
            q,
            d,
            14.5,
            91.0,
            if i % 2 == 0 {
                col(179, 166, 126)
            } else {
                col(166, 155, 119)
            },
        );
        draw_line(
            q.x - side.x * 42.0 - d.x * 6.0,
            q.y - side.y * 42.0 - d.y * 6.0,
            q.x + side.x * 42.0 - d.x * 6.0,
            q.y + side.y * 42.0 - d.y * 6.0,
            1.5,
            rgba(91, 87, 71, 150),
        );
    }
    for s in [-1.0, 1.0] {
        let q = p + side * (51.0 * s);
        draw_line(
            q.x - d.x * 99.0,
            q.y - d.y * 99.0,
            q.x + d.x * 99.0,
            q.y + d.y * 99.0,
            7.0,
            col(101, 101, 85),
        );
        draw_line(
            q.x - d.x * 99.0,
            q.y - d.y * 99.0 - 2.0,
            q.x + d.x * 99.0,
            q.y + d.y * 99.0 - 2.0,
            2.0,
            col(203, 188, 141),
        );
        for i in -3..=3 {
            let r = q + d * (i as f32 * 31.0);
            draw_circle(r.x, r.y - 2.0, 5.0, col(128, 125, 101));
            draw_circle(r.x - 1.0, r.y - 4.0, 3.0, col(192, 178, 137));
        }
    }
}
fn base_ground(p: Vec2, team: usize, time: f32) {
    let accent = team_col(team);
    draw_ellipse(
        p.x + 14.0,
        p.y + 20.0,
        205.0,
        111.0,
        0.0,
        rgba(17, 32, 32, 120),
    );
    draw_circle(p.x, p.y, 180.0, col(68, 79, 71));
    draw_circle(p.x, p.y - 5.0, 169.0, col(117, 120, 99));
    draw_circle(p.x, p.y - 8.0, 151.0, col(77, 94, 83));
    draw_circle(p.x, p.y - 8.0, 135.0, team_dark(team));
    draw_circle(p.x, p.y - 8.0, 124.0, col(42, 66, 63));
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let q = p + vec2(a.cos() * 145.0, a.sin() * 145.0 - 8.0);
        diamond(
            q,
            8.0,
            13.0,
            if i % 2 == 0 {
                col(167, 160, 123)
            } else {
                col(113, 117, 96)
            },
        );
    }
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0
            + time * 0.08 * if team == 0 { 1.0 } else { -1.0 };
        let q = p + vec2(a.cos() * 108.0, a.sin() * 62.0 - 8.0);
        diamond(q, 4.0, 8.0, translucent(accent, 0.5));
    }
    draw_circle(
        p.x,
        p.y - 8.0,
        78.0 + (time * 1.5).sin() * 2.0,
        rgba(25, 46, 46, 170),
    );
}

pub fn terrain(time: f32, center: Vec2) {
    draw_rectangle(
        center.x - 1240.0,
        center.y - 810.0,
        2480.0,
        1620.0,
        col(31, 57, 44),
    );
    draw_rectangle(0.0, 0.0, MAP, MAP, col(61, 99, 58));

    let min_x = ((center.x - 1200.0).max(0.0) / 110.0) as i32 - 1;
    let max_x = ((center.x + 1200.0).min(MAP) / 110.0) as i32 + 1;
    let min_y = ((center.y - 780.0).max(0.0) / 110.0) as i32 - 1;
    let max_y = ((center.y + 780.0).min(MAP) / 110.0) as i32 + 1;
    for iy in min_y..=max_y {
        for ix in min_x..=max_x {
            grass_tile(
                vec2(ix as f32 * 110.0 + 35.0, iy as f32 * 110.0 + 40.0),
                ix,
                iy,
            );
        }
    }
    paths(center);
    river(center, time);

    for (team, &p) in BASES.iter().enumerate() {
        if visible(center, p, 230.0) {
            base_ground(p, team, time);
        }
    }

    let tree_min_x = ((center.x - 1240.0).max(0.0) / 175.0) as i32 - 1;
    let tree_max_x = ((center.x + 1240.0).min(MAP) / 175.0) as i32 + 1;
    let tree_min_y = ((center.y - 810.0).max(0.0) / 175.0) as i32 - 1;
    let tree_max_y = ((center.y + 810.0).min(MAP) / 175.0) as i32 + 1;
    for iy in tree_min_y..=tree_max_y {
        for ix in tree_min_x..=tree_max_x {
            let n = hash(ix, iy, 101);
            let p = vec2(
                ix as f32 * 175.0 + n * 105.0,
                iy as f32 * 175.0 + hash(ix, iy, 102) * 105.0,
            );
            if p.x < 65.0 || p.y < 65.0 || p.x > MAP - 65.0 || p.y > MAP - 65.0 {
                continue;
            }
            if (p.x - p.y).abs() < 145.0
                || lane_distance(p) < 105.0
                || BASES.iter().any(|b| b.distance(p) < 245.0)
            {
                continue;
            }
            if n > 0.36 {
                conifer(p, 46.0 + hash(ix, iy, 103) * 28.0, ix * 71 + iy);
                if n > 0.8 {
                    conifer(p + vec2(43.0, 24.0), 35.0 + n * 14.0, ix * 83 - iy);
                }
            } else if n > 0.17 {
                rock(p, 13.0 + n * 23.0, ix * 51 + iy);
            }
        }
    }

    for iy in min_y..=max_y {
        for ix in min_x..=max_x {
            let n = hash(ix, iy, 141);
            if n < 0.58 {
                continue;
            }
            let p = vec2(
                ix as f32 * 110.0 + hash(ix, iy, 142) * 100.0,
                iy as f32 * 110.0 + hash(ix, iy, 143) * 100.0,
            );
            if lane_distance(p) < 61.0 || (p.x - p.y).abs() < 105.0 {
                continue;
            }
            if n > 0.9 {
                rock(p, 8.0 + n * 7.0, ix * 97 + iy);
            } else {
                flower(p, ix * 131 + iy);
                if n > 0.78 {
                    flower(p + vec2(11.0, 5.0), ix * 137 - iy);
                }
            }
        }
    }

    for i in 0..30 {
        let t = 30.0 + i as f32 * 110.0;
        for p in [
            vec2(t, 25.0),
            vec2(MAP - 25.0, t),
            vec2(t, MAP - 20.0),
            vec2(25.0, t),
        ] {
            if visible(center, p, 90.0) {
                cliff_piece(p, i + p.x as i32);
            }
        }
    }
}

fn facing(u: &Unit) -> f32 {
    if u.facing.x < -0.05 {
        -1.0
    } else {
        1.0
    }
}
fn local(u: &Unit, x: f32, y: f32) -> Vec2 {
    u.pos + vec2(x * facing(u), y)
}
fn selection(u: &Unit, time: f32, radius: f32) {
    let pulse = (time * 4.0).sin() * 2.0;
    draw_ellipse(
        u.pos.x,
        u.pos.y + 3.0,
        radius + pulse,
        radius * 0.48,
        0.0,
        rgba(114, 247, 210, 45),
    );
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0 + time * 0.6;
        let p = u.pos + vec2(a.cos() * radius, a.sin() * radius * 0.48 + 3.0);
        draw_circle(p.x, p.y, 2.0, col(137, 255, 218));
    }
}
fn shadow(u: &Unit, rx: f32, ry: f32) {
    draw_ellipse(
        u.pos.x + 7.0,
        u.pos.y + 6.0,
        rx,
        ry,
        0.0,
        rgba(11, 20, 25, 120),
    );
}
fn hero_archer(u: &Unit, time: f32) {
    let f = facing(u);
    let bob = (time * 4.2 + u.id as f32).sin() * 1.4;
    let p = |x: f32, y: f32| local(u, x, y + bob);
    let accent = team_col(u.team);
    let violet = col(117, 65, 159);
    let deep = col(53, 37, 78);
    draw_ellipse(
        u.pos.x + 5.0,
        u.pos.y + 5.0,
        24.0,
        9.0,
        0.0,
        rgba(12, 20, 27, 125),
    );
    draw_line(
        p(-8.0, -21.0).x,
        p(-8.0, -21.0).y,
        p(-10.0, 0.0).x,
        p(-10.0, 0.0).y,
        7.0,
        col(43, 39, 54),
    );
    draw_line(
        p(7.0, -21.0).x,
        p(7.0, -21.0).y,
        p(10.0, 0.0).x,
        p(10.0, 0.0).y,
        7.0,
        col(43, 39, 54),
    );
    draw_ellipse(
        p(-11.0, 0.0).x,
        p(-11.0, 0.0).y,
        7.0,
        3.5,
        0.0,
        col(30, 29, 40),
    );
    draw_ellipse(
        p(11.0, 0.0).x,
        p(11.0, 0.0).y,
        7.0,
        3.5,
        0.0,
        col(30, 29, 40),
    );
    draw_triangle(p(-20.0, -21.0), p(-15.0, -58.0), p(16.0, -24.0), deep);
    draw_triangle(p(-15.0, -58.0), p(17.0, -52.0), p(16.0, -24.0), violet);
    draw_triangle(
        p(-15.0, -52.0),
        p(14.0, -53.0),
        p(11.0, -22.0),
        col(91, 52, 128),
    );
    draw_line(
        p(-13.0, -27.0).x,
        p(-13.0, -27.0).y,
        p(13.0, -27.0).x,
        p(13.0, -27.0).y,
        4.0,
        col(202, 151, 71),
    );
    diamond(p(0.0, -27.0), 4.0, 5.0, accent);
    draw_ellipse(p(0.0, -49.0).x, p(0.0, -49.0).y, 15.0, 18.0, 0.0, violet);
    draw_line(
        p(-12.0, -50.0).x,
        p(-12.0, -50.0).y,
        p(19.0 * f, -37.0).x,
        p(19.0 * f, -37.0).y,
        7.0,
        col(151, 103, 123),
    );
    draw_circle(p(19.0, -38.0).x, p(19.0, -38.0).y, 4.0, col(229, 182, 143));
    draw_ellipse(
        p(0.0, -70.0).x,
        p(0.0, -70.0).y,
        11.0,
        14.0,
        0.0,
        col(229, 182, 143),
    );
    draw_triangle(p(-15.0, -70.0), p(0.0, -91.0), p(15.0, -69.0), deep);
    draw_triangle(p(-15.0, -70.0), p(0.0, -91.0), p(2.0, -67.0), violet);
    draw_ellipse(
        p(-7.0, -72.0).x,
        p(-7.0, -72.0).y,
        5.0,
        11.0,
        -0.25 * f,
        col(60, 38, 66),
    );
    draw_circle(p(5.0, -72.0).x, p(5.0, -72.0).y, 1.5, col(202, 238, 207));
    draw_line(
        p(-3.0, -62.0).x,
        p(-3.0, -62.0).y,
        p(5.0, -62.0).x,
        p(5.0, -62.0).y,
        1.5,
        col(177, 116, 112),
    );
    let bow = p(24.0, -44.0);
    draw_line(
        bow.x,
        bow.y - 24.0,
        bow.x + 8.0 * f,
        bow.y,
        3.0,
        col(218, 166, 82),
    );
    draw_line(
        bow.x + 8.0 * f,
        bow.y,
        bow.x,
        bow.y + 24.0,
        3.0,
        col(169, 110, 57),
    );
    draw_line(
        bow.x,
        bow.y - 24.0,
        bow.x - 5.0 * f,
        bow.y,
        1.0,
        col(224, 221, 184),
    );
    draw_line(
        bow.x - 5.0 * f,
        bow.y,
        bow.x,
        bow.y + 24.0,
        1.0,
        col(224, 221, 184),
    );
    draw_line(
        bow.x - 16.0 * f,
        bow.y,
        bow.x + 22.0 * f,
        bow.y,
        1.8,
        col(218, 211, 172),
    );
    draw_triangle(
        bow + vec2(25.0 * f, 0.0),
        bow + vec2(18.0 * f, -3.0),
        bow + vec2(18.0 * f, 3.0),
        accent,
    );
}
fn hero_knight(u: &Unit, time: f32) {
    let f = facing(u);
    let bob = (time * 3.4 + u.id as f32).sin().abs() * 1.3;
    let p = |x: f32, y: f32| local(u, x, y - bob);
    let accent = team_col(u.team);
    draw_ellipse(
        u.pos.x + 6.0,
        u.pos.y + 6.0,
        27.0,
        10.0,
        0.0,
        rgba(12, 20, 26, 130),
    );
    draw_line(
        p(-9.0, -24.0).x,
        p(-9.0, -24.0).y,
        p(-11.0, -1.0).x,
        p(-11.0, -1.0).y,
        10.0,
        col(63, 67, 73),
    );
    draw_line(
        p(9.0, -24.0).x,
        p(9.0, -24.0).y,
        p(11.0, -1.0).x,
        p(11.0, -1.0).y,
        10.0,
        col(63, 67, 73),
    );
    draw_ellipse(
        p(-12.0, 0.0).x,
        p(-12.0, 0.0).y,
        9.0,
        4.0,
        0.0,
        col(42, 45, 51),
    );
    draw_ellipse(
        p(12.0, 0.0).x,
        p(12.0, 0.0).y,
        9.0,
        4.0,
        0.0,
        col(42, 45, 51),
    );
    draw_triangle(
        p(-22.0, -26.0),
        p(-16.0, -57.0),
        p(18.0, -27.0),
        col(103, 65, 37),
    );
    draw_ellipse(
        p(0.0, -44.0).x,
        p(0.0, -44.0).y,
        20.0,
        24.0,
        0.0,
        col(180, 119, 46),
    );
    draw_ellipse(
        p(-4.0, -47.0).x,
        p(-4.0, -47.0).y,
        13.0,
        18.0,
        0.0,
        col(224, 167, 72),
    );
    draw_line(
        p(-17.0, -35.0).x,
        p(-17.0, -35.0).y,
        p(17.0, -35.0).x,
        p(17.0, -35.0).y,
        5.0,
        col(78, 65, 52),
    );
    diamond(p(0.0, -43.0), 6.0, 8.0, accent);
    draw_circle(p(-18.0, -57.0).x, p(-18.0, -57.0).y, 9.0, col(226, 176, 83));
    draw_circle(p(18.0, -57.0).x, p(18.0, -57.0).y, 9.0, col(151, 96, 40));
    draw_ellipse(
        p(0.0, -70.0).x,
        p(0.0, -70.0).y,
        14.0,
        15.0,
        0.0,
        col(202, 143, 60),
    );
    draw_rectangle(
        p(-13.0, -73.0).x,
        p(-13.0, -73.0).y,
        26.0 * f,
        10.0,
        col(68, 68, 65),
    );
    draw_line(
        p(-10.0, -70.0).x,
        p(-10.0, -70.0).y,
        p(10.0, -70.0).x,
        p(10.0, -70.0).y,
        2.0,
        col(239, 199, 99),
    );
    draw_circle(p(6.0, -70.0).x, p(6.0, -70.0).y, 1.5, accent);
    draw_triangle(
        p(-6.0, -83.0),
        p(3.0, -100.0),
        p(8.0, -82.0),
        col(116, 48, 42),
    );
    draw_triangle(
        p(0.0, -84.0),
        p(11.0, -96.0),
        p(8.0, -81.0),
        col(224, 117, 48),
    );
    let shield = p(-21.0, -42.0);
    draw_ellipse(shield.x, shield.y, 14.0, 22.0, -0.12 * f, col(71, 64, 57));
    draw_ellipse(
        shield.x - 1.0 * f,
        shield.y - 1.0,
        11.0,
        18.0,
        -0.12 * f,
        col(212, 150, 59),
    );
    diamond(shield, 5.0, 11.0, team_dark(u.team));
    diamond(shield, 2.5, 6.0, accent);
    let hand = p(22.0, -45.0);
    draw_line(
        hand.x,
        hand.y,
        hand.x + 15.0 * f,
        hand.y - 39.0,
        5.0,
        col(218, 222, 205),
    );
    draw_line(
        hand.x + 2.0 * f,
        hand.y - 5.0,
        hand.x + 14.0 * f,
        hand.y - 37.0,
        1.4,
        col(255, 246, 199),
    );
    draw_triangle(
        hand + vec2(15.0 * f, -43.0),
        hand + vec2(10.0 * f, -35.0),
        hand + vec2(19.0 * f, -37.0),
        col(242, 239, 210),
    );
    draw_line(
        hand.x - 5.0,
        hand.y - 3.0,
        hand.x + 6.0,
        hand.y + 3.0,
        4.0,
        col(238, 183, 73),
    );
}
fn hero_mage(u: &Unit, time: f32) {
    let f = facing(u);
    let phase = time * 2.7 + u.id as f32;
    let hover = 3.0 + phase.sin() * 2.0;
    let p = |x: f32, y: f32| local(u, x, y - hover);
    let accent = team_col(u.team);
    draw_ellipse(
        u.pos.x + 4.0,
        u.pos.y + 6.0,
        24.0,
        8.0,
        0.0,
        rgba(11, 21, 29, 105),
    );
    draw_ellipse(
        u.pos.x,
        u.pos.y + 2.0,
        18.0 + phase.sin(),
        5.0,
        0.0,
        rgba(71, 224, 235, 38),
    );
    draw_triangle(
        p(-23.0, 0.0),
        p(-11.0, -53.0),
        p(21.0, 0.0),
        col(33, 72, 105),
    );
    draw_triangle(
        p(-11.0, -53.0),
        p(13.0, -49.0),
        p(21.0, 0.0),
        col(42, 125, 146),
    );
    draw_triangle(
        p(-11.0, -53.0),
        p(1.0, -48.0),
        p(-5.0, -1.0),
        col(75, 175, 180),
    );
    draw_line(
        p(-18.0, -5.0).x,
        p(-18.0, -5.0).y,
        p(17.0, -5.0).x,
        p(17.0, -5.0).y,
        3.0,
        col(116, 220, 215),
    );
    draw_ellipse(
        p(0.0, -48.0).x,
        p(0.0, -48.0).y,
        15.0,
        18.0,
        0.0,
        col(47, 114, 142),
    );
    diamond(p(0.0, -45.0), 5.0, 8.0, col(144, 244, 237));
    draw_line(
        p(-11.0, -51.0).x,
        p(-11.0, -51.0).y,
        p(-23.0, -31.0).x,
        p(-23.0, -31.0).y,
        7.0,
        col(44, 99, 129),
    );
    draw_circle(
        p(-23.0, -30.0).x,
        p(-23.0, -30.0).y,
        4.0,
        col(221, 185, 156),
    );
    draw_ellipse(
        p(0.0, -70.0).x,
        p(0.0, -70.0).y,
        11.0,
        14.0,
        0.0,
        col(225, 190, 164),
    );
    draw_triangle(
        p(-17.0, -70.0),
        p(-2.0, -96.0),
        p(17.0, -68.0),
        col(30, 66, 104),
    );
    draw_triangle(
        p(-17.0, -70.0),
        p(-2.0, -96.0),
        p(-5.0, -66.0),
        col(48, 129, 157),
    );
    draw_ellipse(
        p(-7.0, -71.0).x,
        p(-7.0, -71.0).y,
        4.0,
        10.0,
        -0.2 * f,
        col(207, 231, 214),
    );
    draw_circle(p(5.0, -71.0).x, p(5.0, -71.0).y, 1.7, col(117, 249, 246));
    let staff_bottom = p(23.0, 0.0);
    let staff_top = p(26.0, -83.0);
    draw_line(
        staff_bottom.x,
        staff_bottom.y,
        staff_top.x,
        staff_top.y,
        4.0,
        col(100, 71, 64),
    );
    draw_line(
        staff_bottom.x - 1.0,
        staff_bottom.y,
        staff_top.x - 1.0,
        staff_top.y,
        1.2,
        col(190, 143, 84),
    );
    let orb = staff_top + vec2(0.0, -7.0 - phase.sin() * 2.0);
    draw_circle(orb.x, orb.y, 12.0, rgba(77, 231, 239, 30));
    draw_circle(orb.x, orb.y, 7.0, col(74, 202, 220));
    draw_circle(orb.x - 2.0, orb.y - 2.0, 3.0, col(207, 255, 244));
    for i in 0..3 {
        let a = phase + i as f32 * std::f32::consts::TAU / 3.0;
        let q = orb + vec2(a.cos() * 15.0, a.sin() * 7.0);
        diamond(q, 2.0, 3.0, accent);
    }
}

fn minion(u: &Unit, time: f32, ranged: bool) {
    let f = facing(u);
    let phase = time * 7.0 + u.id as f32 * 1.7;
    let step = phase.sin() * 2.0;
    let p = |x: f32, y: f32| local(u, x, y);
    let accent = team_col(u.team);
    let dark = team_dark(u.team);
    shadow(u, 16.0, 6.0);
    draw_line(
        p(-6.0, -14.0).x,
        p(-6.0, -14.0).y,
        p(-7.0 - step, 0.0).x,
        p(-7.0 - step, 0.0).y,
        5.0,
        col(55, 57, 57),
    );
    draw_line(
        p(6.0, -14.0).x,
        p(6.0, -14.0).y,
        p(7.0 + step, 0.0).x,
        p(7.0 + step, 0.0).y,
        5.0,
        col(55, 57, 57),
    );
    draw_ellipse(p(0.0, -25.0).x, p(0.0, -25.0).y, 13.0, 17.0, 0.0, dark);
    draw_ellipse(p(-2.0, -28.0).x, p(-2.0, -28.0).y, 9.0, 11.0, 0.0, accent);
    draw_line(
        p(-10.0, -19.0).x,
        p(-10.0, -19.0).y,
        p(10.0, -19.0).x,
        p(10.0, -19.0).y,
        3.0,
        col(194, 167, 105),
    );
    draw_circle(p(0.0, -45.0).x, p(0.0, -45.0).y, 10.0, col(170, 155, 123));
    draw_triangle(p(-12.0, -45.0), p(0.0, -60.0), p(12.0, -45.0), dark);
    draw_rectangle(
        p(-9.0, -47.0).x,
        p(-9.0, -47.0).y,
        18.0 * f,
        6.0,
        col(51, 62, 62),
    );
    draw_circle(p(4.0, -44.0).x, p(4.0, -44.0).y, 1.5, accent);
    if ranged {
        let q = p(15.0, -28.0);
        draw_line(q.x, q.y - 15.0, q.x + 5.0 * f, q.y, 2.0, col(188, 141, 75));
        draw_line(q.x + 5.0 * f, q.y, q.x, q.y + 15.0, 2.0, col(188, 141, 75));
        draw_line(q.x, q.y - 15.0, q.x, q.y + 15.0, 0.8, col(225, 216, 178));
        draw_circle(q.x - 3.0 * f, q.y, 3.0, col(205, 176, 129));
    } else {
        let q = p(14.0, -26.0);
        draw_line(
            q.x,
            q.y + 6.0,
            q.x + 8.0 * f,
            q.y - 19.0,
            3.5,
            col(211, 215, 195),
        );
        draw_line(
            q.x - 4.0,
            q.y + 2.0,
            q.x + 4.0,
            q.y + 5.0,
            2.5,
            col(209, 165, 78),
        );
        let shield = p(-13.0, -26.0);
        draw_circle(shield.x, shield.y, 9.0, col(79, 79, 69));
        draw_circle(shield.x, shield.y, 6.0, accent);
        draw_circle(shield.x, shield.y, 2.0, col(211, 190, 128));
    }
}
fn tower(u: &Unit, time: f32) {
    let p = u.pos;
    let accent = team_col(u.team);
    let dark = team_dark(u.team);
    draw_ellipse(
        p.x + 13.0,
        p.y + 11.0,
        48.0,
        17.0,
        0.0,
        rgba(10, 20, 25, 130),
    );
    draw_ellipse(p.x, p.y + 1.0, 43.0, 17.0, 0.0, col(64, 73, 69));
    draw_rectangle(p.x - 33.0, p.y - 80.0, 66.0, 81.0, col(77, 85, 78));
    draw_triangle(
        p + vec2(-33.0, -80.0),
        p + vec2(-19.0, -88.0),
        p + vec2(-19.0, 0.0),
        col(119, 119, 98),
    );
    draw_rectangle(p.x - 19.0, p.y - 82.0, 7.0, 81.0, col(135, 130, 103));
    for y in [-18.0, -42.0, -66.0] {
        draw_line(
            p.x - 31.0,
            p.y + y,
            p.x + 32.0,
            p.y + y,
            2.0,
            col(53, 65, 61),
        );
    }
    draw_rectangle(p.x - 38.0, p.y - 91.0, 76.0, 16.0, col(108, 111, 93));
    for i in -2..=2 {
        draw_rectangle(
            p.x + i as f32 * 16.0 - 5.0,
            p.y - 103.0,
            10.0,
            15.0,
            col(127, 125, 100),
        );
        draw_line(
            p.x + i as f32 * 16.0 - 4.0,
            p.y - 102.0,
            p.x + i as f32 * 16.0 + 4.0,
            p.y - 102.0,
            2.0,
            col(177, 161, 119),
        );
    }
    draw_rectangle(p.x - 7.0, p.y - 62.0, 14.0, 25.0, dark);
    diamond(p + vec2(0.0, -51.0), 4.0, 8.0, accent);
    let glow = 10.0 + (time * 2.5 + u.id as f32).sin() * 2.0;
    draw_circle(p.x, p.y - 116.0, glow + 9.0, translucent(accent, 0.11));
    diamond(p + vec2(0.0, -116.0), 10.0, 17.0, dark);
    diamond(p + vec2(-1.0, -118.0), 6.0, 12.0, accent);
    diamond(p + vec2(-3.0, -123.0), 2.0, 5.0, col(225, 255, 230));
    let banner = p + vec2(29.0, -72.0);
    draw_triangle(
        banner,
        banner + vec2(20.0 * facing(u), 5.0),
        banner + vec2(0.0, 27.0),
        dark,
    );
    draw_triangle(
        banner + vec2(0.0, 4.0),
        banner + vec2(14.0 * facing(u), 7.0),
        banner + vec2(0.0, 18.0),
        accent,
    );
}
fn core(u: &Unit, time: f32) {
    let p = u.pos;
    let accent = team_col(u.team);
    let dark = team_dark(u.team);
    let phase = time * 1.8 + u.team as f32;
    draw_ellipse(
        p.x + 10.0,
        p.y + 12.0,
        59.0,
        20.0,
        0.0,
        rgba(9, 18, 25, 140),
    );
    draw_ellipse(p.x, p.y + 2.0, 53.0, 21.0, 0.0, col(72, 81, 75));
    draw_ellipse(p.x, p.y - 4.0, 43.0, 16.0, 0.0, col(140, 133, 103));
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0;
        let q = p + vec2(a.cos() * 35.0, a.sin() * 13.0 - 5.0);
        draw_line(
            q.x,
            q.y,
            q.x + a.cos() * 5.0,
            q.y - 31.0,
            8.0,
            col(92, 99, 85),
        );
        diamond(q + vec2(0.0, -32.0), 5.0, 9.0, accent);
    }
    let c = p + vec2(0.0, -62.0 + phase.sin() * 4.0);
    draw_circle(c.x, c.y, 39.0 + phase.sin() * 3.0, translucent(accent, 0.1));
    diamond(c + vec2(4.0, 8.0), 25.0, 48.0, dark);
    diamond(c, 22.0, 47.0, accent);
    draw_triangle(
        c + vec2(0.0, -47.0),
        c + vec2(-22.0, 0.0),
        c + vec2(-3.0, 5.0),
        col(174, 247, 222),
    );
    draw_triangle(
        c + vec2(0.0, -47.0),
        c + vec2(-3.0, 5.0),
        c + vec2(0.0, 37.0),
        rgba(226, 255, 235, 150),
    );
    diamond(c + vec2(-5.0, -13.0), 5.0, 14.0, rgba(240, 255, 241, 190));
    for i in 0..5 {
        let a = phase * 0.65 + i as f32 * std::f32::consts::TAU / 5.0;
        let q = c + vec2(a.cos() * 43.0, a.sin() * 17.0);
        diamond(q, 3.0, 5.0, col(215, 240, 204));
    }
}

pub fn unit(u: &Unit, time: f32, selected: bool) {
    if u.hp <= 0.0 {
        return;
    }
    if selected {
        let radius = match u.kind {
            Kind::Tower => 48.0,
            Kind::Core => 61.0,
            Kind::Hero(_) => 31.0,
            _ => 22.0,
        };
        selection(u, time, radius);
    }
    match u.kind {
        Kind::Hero(0) => hero_archer(u, time),
        Kind::Hero(1) => hero_knight(u, time),
        Kind::Hero(2) => hero_mage(u, time),
        Kind::Hero(_) => hero_archer(u, time),
        Kind::Melee => minion(u, time, false),
        Kind::Ranged => minion(u, time, true),
        Kind::Tower => tower(u, time),
        Kind::Core => core(u, time),
    }
}

fn pp(p: Vec2, s: f32, x: f32, y: f32) -> Vec2 {
    p + vec2(x * s, y * s)
}
fn pc(p: Vec2, s: f32, x: f32, y: f32, r: f32, color: Color) {
    let q = pp(p, s, x, y);
    draw_circle(q.x, q.y, r * s, color);
}
fn pe(p: Vec2, s: f32, x: f32, y: f32, w: f32, h: f32, color: Color) {
    let q = pp(p, s, x, y);
    draw_ellipse(q.x, q.y, w * s, h * s, 0.0, color);
}
fn pt(p: Vec2, s: f32, a: Vec2, b: Vec2, c: Vec2, color: Color) {
    draw_triangle(
        pp(p, s, a.x, a.y),
        pp(p, s, b.x, b.y),
        pp(p, s, c.x, c.y),
        color,
    );
}
fn pl(p: Vec2, s: f32, a: Vec2, b: Vec2, width: f32, color: Color) {
    let a = pp(p, s, a.x, a.y);
    let b = pp(p, s, b.x, b.y);
    draw_line(a.x, a.y, b.x, b.y, width * s, color);
}
fn portrait_frame(p: Vec2, s: f32, accent: Color) {
    pc(p, s, 0.0, 2.0, 51.0, rgba(9, 17, 28, 180));
    pc(p, s, 0.0, 0.0, 49.0, col(31, 43, 53));
    pc(p, s, 0.0, -3.0, 44.0, col(43, 58, 65));
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.0;
        let q = p + vec2(a.cos() * 48.0 * s, a.sin() * 48.0 * s);
        draw_circle(
            q.x,
            q.y,
            if i % 3 == 0 { 1.7 * s } else { 0.8 * s },
            if i % 3 == 0 {
                accent
            } else {
                col(157, 145, 106)
            },
        );
    }
    pt(
        p,
        s,
        vec2(-43.0, 32.0),
        vec2(-48.0, 19.0),
        vec2(-35.0, 22.0),
        col(196, 168, 98),
    );
    pt(
        p,
        s,
        vec2(43.0, 32.0),
        vec2(48.0, 19.0),
        vec2(35.0, 22.0),
        col(196, 168, 98),
    );
}

pub fn portrait(hero: usize, p: Vec2, scale: f32) {
    let s = scale;
    match hero {
        1 => {
            let amber = col(236, 177, 72);
            portrait_frame(p, s, amber);
            pc(p, s, 0.0, 16.0, 31.0, rgba(224, 151, 53, 24));
            pt(
                p,
                s,
                vec2(-43.0, 47.0),
                vec2(-30.0, 19.0),
                vec2(36.0, 47.0),
                col(88, 58, 41),
            );
            pe(p, s, 0.0, 33.0, 32.0, 22.0, col(180, 119, 46));
            pe(p, s, -7.0, 29.0, 18.0, 15.0, col(230, 176, 80));
            pc(p, s, -28.0, 24.0, 12.0, col(218, 161, 65));
            pc(p, s, 28.0, 24.0, 12.0, col(143, 91, 40));
            pe(p, s, 0.0, 2.0, 7.0, 12.0, col(193, 143, 103));
            pe(p, s, 0.0, -11.0, 17.0, 22.0, col(220, 171, 126));
            pt(
                p,
                s,
                vec2(-21.0, -13.0),
                vec2(-12.0, -37.0),
                vec2(18.0, -17.0),
                col(192, 133, 51),
            );
            pe(p, s, 0.0, -22.0, 21.0, 18.0, amber);
            pt(
                p,
                s,
                vec2(-21.0, -19.0),
                vec2(-17.0, 7.0),
                vec2(-10.0, -7.0),
                col(154, 99, 43),
            );
            pt(
                p,
                s,
                vec2(21.0, -19.0),
                vec2(17.0, 7.0),
                vec2(10.0, -7.0),
                col(133, 85, 41),
            );
            pl(
                p,
                s,
                vec2(-19.0, -12.0),
                vec2(19.0, -12.0),
                5.0,
                col(77, 70, 59),
            );
            pl(
                p,
                s,
                vec2(-14.0, -8.0),
                vec2(14.0, -8.0),
                2.0,
                col(250, 207, 107),
            );
            pc(p, s, 7.0, -7.0, 1.8, col(87, 231, 210));
            pt(
                p,
                s,
                vec2(-7.0, -37.0),
                vec2(1.0, -54.0),
                vec2(9.0, -35.0),
                col(151, 53, 42),
            );
            pt(
                p,
                s,
                vec2(0.0, -38.0),
                vec2(13.0, -50.0),
                vec2(9.0, -34.0),
                col(237, 112, 47),
            );
            pl(p, s, vec2(-7.0, 5.0), vec2(7.0, 5.0), 1.4, col(142, 88, 77));
            let d = pp(p, s, 0.0, 32.0);
            diamond(d, 7.0 * s, 10.0 * s, col(112, 51, 43));
            diamond(d, 3.0 * s, 6.0 * s, amber);
        }
        2 => {
            let cyan = col(100, 234, 235);
            portrait_frame(p, s, cyan);
            pc(p, s, 0.0, -3.0, 38.0, rgba(74, 222, 232, 22));
            pt(
                p,
                s,
                vec2(-43.0, 47.0),
                vec2(-24.0, 15.0),
                vec2(39.0, 47.0),
                col(32, 75, 108),
            );
            pt(
                p,
                s,
                vec2(-24.0, 15.0),
                vec2(1.0, 19.0),
                vec2(-4.0, 47.0),
                col(62, 150, 165),
            );
            pe(p, s, 0.0, 2.0, 7.0, 12.0, col(205, 169, 144));
            pe(p, s, 0.0, -12.0, 16.0, 22.0, col(230, 194, 164));
            pt(
                p,
                s,
                vec2(-27.0, -10.0),
                vec2(-3.0, -49.0),
                vec2(27.0, -8.0),
                col(29, 64, 103),
            );
            pt(
                p,
                s,
                vec2(-27.0, -10.0),
                vec2(-3.0, -49.0),
                vec2(-8.0, -6.0),
                col(48, 132, 157),
            );
            pt(
                p,
                s,
                vec2(-18.0, -16.0),
                vec2(-12.0, 12.0),
                vec2(-4.0, -14.0),
                col(207, 231, 215),
            );
            pt(
                p,
                s,
                vec2(17.0, -18.0),
                vec2(14.0, 11.0),
                vec2(7.0, -15.0),
                col(175, 216, 211),
            );
            pl(
                p,
                s,
                vec2(-10.0, -13.0),
                vec2(-3.0, -14.0),
                1.5,
                col(63, 82, 91),
            );
            pl(
                p,
                s,
                vec2(4.0, -14.0),
                vec2(11.0, -13.0),
                1.5,
                col(63, 82, 91),
            );
            pc(p, s, -6.0, -10.0, 1.8, cyan);
            pc(p, s, 7.0, -10.0, 1.8, cyan);
            pl(
                p,
                s,
                vec2(-5.0, 3.0),
                vec2(5.0, 3.0),
                1.2,
                col(164, 107, 105),
            );
            let d = pp(p, s, 0.0, 31.0);
            diamond(d, 7.0 * s, 11.0 * s, col(36, 101, 131));
            diamond(d, 3.5 * s, 7.0 * s, cyan);
            for i in 0..3 {
                let a = i as f32 * 2.1 - 0.5;
                let q = pp(p, s, a.cos() * 36.0, -19.0 + a.sin() * 24.0);
                diamond(q, 2.0 * s, 3.5 * s, cyan);
            }
        }
        _ => {
            let violet = col(177, 119, 222);
            portrait_frame(p, s, violet);
            pc(p, s, 0.0, -4.0, 37.0, rgba(153, 89, 199, 22));
            pt(
                p,
                s,
                vec2(-44.0, 47.0),
                vec2(-27.0, 14.0),
                vec2(40.0, 47.0),
                col(54, 36, 78),
            );
            pt(
                p,
                s,
                vec2(-27.0, 14.0),
                vec2(7.0, 18.0),
                vec2(31.0, 47.0),
                col(111, 60, 150),
            );
            pe(p, s, 0.0, 2.0, 7.0, 12.0, col(205, 151, 122));
            pe(p, s, 0.0, -12.0, 16.0, 22.0, col(233, 187, 147));
            pt(
                p,
                s,
                vec2(-27.0, -10.0),
                vec2(0.0, -49.0),
                vec2(27.0, -8.0),
                col(54, 35, 76),
            );
            pt(
                p,
                s,
                vec2(-27.0, -10.0),
                vec2(0.0, -49.0),
                vec2(-8.0, -6.0),
                col(125, 70, 164),
            );
            pe(p, s, -11.0, -11.0, 6.0, 20.0, col(67, 40, 67));
            pt(
                p,
                s,
                vec2(13.0, -27.0),
                vec2(17.0, 7.0),
                vec2(7.0, -12.0),
                col(76, 43, 68),
            );
            pl(
                p,
                s,
                vec2(-10.0, -13.0),
                vec2(-3.0, -14.0),
                1.5,
                col(84, 53, 65),
            );
            pl(
                p,
                s,
                vec2(4.0, -14.0),
                vec2(11.0, -13.0),
                1.5,
                col(84, 53, 65),
            );
            pc(p, s, -6.0, -10.0, 1.7, col(182, 239, 204));
            pc(p, s, 7.0, -10.0, 1.7, col(182, 239, 204));
            pl(
                p,
                s,
                vec2(-5.0, 3.0),
                vec2(5.0, 3.0),
                1.2,
                col(172, 105, 102),
            );
            pl(
                p,
                s,
                vec2(-26.0, 17.0),
                vec2(27.0, 17.0),
                3.0,
                col(211, 156, 77),
            );
            let d = pp(p, s, 0.0, 29.0);
            diamond(d, 6.0 * s, 9.0 * s, col(217, 165, 81));
            diamond(d, 3.0 * s, 5.0 * s, violet);
            pl(
                p,
                s,
                vec2(28.0, 31.0),
                vec2(38.0, -24.0),
                2.5,
                col(211, 159, 79),
            );
            pl(
                p,
                s,
                vec2(38.0, -24.0),
                vec2(43.0, 29.0),
                2.0,
                col(163, 103, 59),
            );
        }
    }
}
