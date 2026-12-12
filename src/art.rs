use crate::contract::*;
use macroquad::prelude::*;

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
    let mut best = SIZE;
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
fn broadleaf(p: Vec2, size: f32, seed: i32) {
    let variant = (hash(seed, 1, 201) * 3.0) as usize;
    let (dark, mid, light) = match variant {
        0 => (col(25, 65, 47), col(48, 105, 59), col(104, 145, 70)),
        1 => (col(34, 68, 56), col(55, 117, 75), col(127, 157, 79)),
        _ => (col(43, 63, 45), col(77, 111, 55), col(151, 160, 75)),
    };
    draw_ellipse(
        p.x + 10.0,
        p.y + 7.0,
        size * 0.65,
        size * 0.22,
        0.15,
        rgba(15, 34, 28, 115),
    );
    draw_line(
        p.x,
        p.y,
        p.x - size * 0.08,
        p.y - size * 0.85,
        size * 0.13,
        col(77, 62, 43),
    );
    draw_line(
        p.x - 2.0,
        p.y - size * 0.3,
        p.x - size * 0.36,
        p.y - size * 0.72,
        size * 0.07,
        col(95, 76, 46),
    );
    let crown = p + vec2(0.0, -size * 0.88);
    for offset in [vec2(-0.4, 0.0), vec2(0.35, 0.02), vec2(0.0, -0.34)] {
        let q = crown + vec2(offset.x * size, offset.y * size);
        draw_circle(q.x, q.y, size * 0.47, dark);
    }
    for offset in [
        vec2(-0.38, -0.08),
        vec2(0.28, -0.12),
        vec2(-0.03, -0.43),
        vec2(0.0, 0.08),
    ] {
        let q = crown + vec2(offset.x * size, offset.y * size);
        draw_circle(q.x, q.y, size * 0.34, mid);
    }
    draw_circle(
        crown.x - size * 0.24,
        crown.y - size * 0.32,
        size * 0.2,
        light,
    );
    draw_circle(
        crown.x + size * 0.15,
        crown.y - size * 0.42,
        size * 0.13,
        light,
    );
    draw_circle(
        crown.x - size * 0.43,
        crown.y - size * 0.05,
        size * 0.07,
        rgba(190, 205, 116, 150),
    );
}
fn forest_cluster(p: Vec2, size: f32, seed: i32, density: f32) {
    draw_ellipse(
        p.x,
        p.y + 10.0,
        size * 1.25,
        size * 0.47,
        0.0,
        rgba(26, 63, 43, 85),
    );
    conifer(p, size, seed);
    broadleaf(p + vec2(-size * 0.7, size * 0.27), size * 0.72, seed + 17);
    if density > 0.56 {
        conifer(p + vec2(size * 0.73, size * 0.32), size * 0.68, seed - 29);
    }
    if density > 0.78 {
        broadleaf(p + vec2(size * 0.26, -size * 0.48), size * 0.63, seed + 43);
    }
    for i in 0..3 {
        let q = p + vec2(
            (hash(seed, i, 207) - 0.5) * size * 1.7,
            hash(seed, i, 208) * size * 0.55,
        );
        draw_line(q.x - 5.0, q.y, q.x, q.y - 8.0, 1.5, col(102, 145, 74));
        draw_line(q.x + 5.0, q.y, q.x, q.y - 8.0, 1.5, col(77, 123, 65));
    }
}
fn mushroom(p: Vec2, size: f32, seed: i32) {
    let glow = if hash(seed, 0, 217) > 0.5 {
        col(107, 227, 187)
    } else {
        col(170, 134, 230)
    };
    draw_line(
        p.x,
        p.y,
        p.x + size * 0.1,
        p.y - size * 0.75,
        size * 0.22,
        col(191, 202, 163),
    );
    draw_ellipse(
        p.x,
        p.y - size * 0.76,
        size * 0.62,
        size * 0.28,
        0.0,
        rgba(glow.r as u8, glow.g as u8, glow.b as u8, 35),
    );
    draw_ellipse(p.x, p.y - size * 0.83, size * 0.48, size * 0.24, 0.0, glow);
    draw_circle(
        p.x - size * 0.17,
        p.y - size * 0.91,
        size * 0.07,
        col(231, 255, 221),
    );
}
fn lane_landmark(p: Vec2, lane: usize, mirror: f32, time: f32) {
    let accent = match lane {
        0 => col(190, 139, 245),
        1 => col(255, 207, 103),
        _ => col(111, 237, 193),
    };
    draw_ellipse(
        p.x + 8.0,
        p.y + 12.0,
        77.0,
        25.0,
        0.0,
        rgba(15, 30, 28, 125),
    );
    draw_ellipse(p.x, p.y + 3.0, 69.0, 23.0, 0.0, col(72, 88, 72));
    draw_ellipse(p.x, p.y, 59.0, 18.0, 0.0, col(139, 137, 103));
    match lane {
        0 => {
            for s in [-1.0, 1.0] {
                let q = p + vec2(s * 34.0, -8.0);
                draw_rectangle(q.x - 10.0, q.y - 68.0, 20.0, 68.0, col(83, 83, 83));
                draw_rectangle(q.x - 8.0, q.y - 66.0, 7.0, 62.0, col(147, 139, 119));
                draw_rectangle(q.x - 14.0, q.y - 74.0, 28.0, 10.0, col(173, 158, 125));
                for y in [-24.0, -43.0, -60.0] {
                    diamond(q + vec2(0.0, y), 3.0, 6.0, accent);
                }
                rock(p + vec2(s * 53.0, 3.0), 12.0, 701 + s as i32);
            }
            draw_rectangle(p.x - 35.0, p.y - 85.0, 70.0, 14.0, col(113, 108, 103));
            draw_triangle(
                p + vec2(-39.0, -85.0),
                p + vec2(-19.0, -105.0),
                p + vec2(-5.0, -85.0),
                col(157, 145, 122),
            );
            draw_triangle(
                p + vec2(39.0, -85.0),
                p + vec2(20.0, -101.0),
                p + vec2(5.0, -85.0),
                col(90, 91, 91),
            );
            let gem = p + vec2(0.0, -53.0 + (time * 1.7).sin() * 4.0);
            draw_circle(gem.x, gem.y, 25.0, rgba(178, 119, 239, 25));
            diamond(gem, 12.0, 21.0, col(77, 49, 105));
            diamond(gem + vec2(-2.0, -2.0), 8.0, 16.0, accent);
            diamond(gem + vec2(-4.0, -8.0), 2.5, 6.0, col(245, 229, 255));
        }
        1 => {
            draw_circle(p.x, p.y - 3.0, 46.0, col(72, 83, 71));
            draw_circle_lines(p.x, p.y - 3.0, 39.0, 5.0, col(201, 171, 101));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let q = p + vec2(a.cos() * 47.0, a.sin() * 17.0 - 3.0);
                diamond(q, 5.0, 10.0, col(174, 158, 112));
                draw_circle(q.x, q.y - 5.0, 2.0, accent);
            }
            for s in [-1.0, 1.0] {
                let q = p + vec2(s * 27.0, -16.0);
                draw_line(q.x, q.y, q.x + s * 8.0, q.y - 58.0, 9.0, col(116, 105, 77));
                draw_triangle(
                    q + vec2(s * 8.0, -55.0),
                    q + vec2(s * 27.0, -78.0),
                    q + vec2(s * 12.0, -39.0),
                    col(224, 187, 104),
                );
            }
            let orb = p + vec2(0.0, -57.0 + (time * 2.0).sin() * 3.0);
            draw_circle(orb.x, orb.y, 34.0, rgba(255, 197, 83, 28));
            draw_circle(orb.x, orb.y, 18.0, col(224, 151, 55));
            draw_circle(orb.x - 4.0, orb.y - 5.0, 11.0, accent);
            draw_circle(orb.x - 8.0, orb.y - 10.0, 4.0, col(255, 250, 202));
            for i in 0..3 {
                let a = time * 0.6 + i as f32 * std::f32::consts::TAU / 3.0;
                diamond(orb + vec2(a.cos() * 30.0, a.sin() * 12.0), 3.0, 6.0, accent);
            }
        }
        _ => {
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                let q = p + vec2(a.cos() * 44.0, a.sin() * 15.0);
                draw_line(
                    q.x,
                    q.y,
                    q.x + mirror * 5.0,
                    q.y - 26.0,
                    8.0,
                    col(86, 96, 80),
                );
                diamond(q + vec2(mirror * 5.0, -28.0), 5.0, 9.0, accent);
            }
            let spine = p + vec2(0.0, -18.0);
            draw_line(
                spine.x - 35.0,
                spine.y,
                spine.x + 34.0,
                spine.y - 39.0,
                8.0,
                col(199, 204, 166),
            );
            for i in 0..4 {
                let q = spine + vec2(-21.0 + i as f32 * 15.0, -10.0 - i as f32 * 6.0);
                draw_line(q.x, q.y, q.x - 14.0, q.y - 24.0, 5.0, col(224, 220, 178));
                draw_line(q.x, q.y, q.x + 13.0, q.y + 11.0, 4.0, col(163, 174, 143));
            }
            let skull = p + vec2(mirror * 35.0, -62.0);
            diamond(skull, 20.0, 17.0, col(211, 213, 171));
            draw_circle(skull.x - 7.0, skull.y - 2.0, 4.0, col(44, 73, 61));
            draw_circle(skull.x + 7.0, skull.y - 2.0, 4.0, col(44, 73, 61));
            draw_triangle(
                skull + vec2(-14.0, -10.0),
                skull + vec2(-30.0, -32.0),
                skull + vec2(-7.0, -15.0),
                col(232, 224, 179),
            );
            draw_triangle(
                skull + vec2(14.0, -10.0),
                skull + vec2(30.0, -32.0),
                skull + vec2(7.0, -15.0),
                col(180, 190, 153),
            );
            mushroom(p + vec2(-45.0, 2.0), 24.0, 811);
            mushroom(p + vec2(46.0, 7.0), 17.0, 812);
        }
    }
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
        stroke_path(lane, 103.0, rgba(25, 42, 34, 130));
        stroke_path(lane, 94.0, col(100, 105, 80));
        stroke_path(lane, 85.0, col(157, 148, 111));
        stroke_path(lane, 72.0, col(190, 177, 135));
        stroke_path(lane, 61.0, rgba(205, 190, 146, 95));
        for si in 0..lane.len() - 1 {
            let a = lane[si];
            let b = lane[si + 1];
            let d = (b - a).normalize();
            let side = vec2(-d.y, d.x);
            let len = a.distance(b);
            let steps = ((len / 39.0) as i32).max(1);
            for j in 0..steps {
                let t = (j as f32 + 0.5) / steps as f32;
                let p = a.lerp(b, t);
                if !visible(center, p, 70.0) {
                    continue;
                }
                let seed = li as i32 * 1009 + si as i32 * 131 + j;
                let n = hash(seed, j, 52);
                let wander = (j as f32 * 1.71 + si as f32).sin() * 5.0;
                let q = p + side * ((n - 0.5) * 48.0 + wander);
                let stone = if n > 0.66 {
                    rgba(235, 217, 167, 90)
                } else if n > 0.33 {
                    rgba(116, 110, 85, 75)
                } else {
                    rgba(91, 99, 76, 65)
                };
                quad(q, d, 18.0 + n * 17.0, 9.0 + n * 8.0, stone);
                quad(
                    q + side * (4.0 + n * 5.0),
                    d + side * (n - 0.5) * 0.25,
                    8.0 + n * 12.0,
                    1.5,
                    rgba(74, 77, 62, 120),
                );
                for s in [-1.0, 1.0] {
                    let edge_n = hash(seed, s as i32, 55);
                    let edge = p + side * s * (43.0 + edge_n * 3.0) + d * (edge_n - 0.5) * 8.0;
                    quad(
                        edge,
                        d + side * (edge_n - 0.5) * 0.2,
                        23.0 + edge_n * 12.0,
                        7.0,
                        if (j + s as i32) % 3 == 0 {
                            col(121, 126, 94)
                        } else {
                            col(143, 139, 103)
                        },
                    );
                    quad(
                        edge + vec2(0.0, -1.5),
                        d,
                        18.0 + edge_n * 10.0,
                        2.0,
                        rgba(218, 203, 150, 150),
                    );
                    if j % 5 == 0 {
                        let moss = edge + side * s * 5.0;
                        draw_circle(moss.x, moss.y, 3.0 + edge_n * 3.0, col(77, 112, 65));
                    }
                }
            }
        }
    }
}
fn river(center: Vec2, time: f32) {
    let points = [
        vec2(-0.03 * SIZE, -0.03 * SIZE),
        vec2(0.11 * SIZE, 0.11 * SIZE),
        vec2(0.25 * SIZE, 0.23 * SIZE),
        vec2(0.37 * SIZE, 0.39 * SIZE),
        vec2(0.50 * SIZE, 0.50 * SIZE),
        vec2(0.62 * SIZE, 0.60 * SIZE),
        vec2(0.76 * SIZE, 0.745 * SIZE),
        vec2(0.895 * SIZE, 0.895 * SIZE),
        vec2(1.03 * SIZE, 1.03 * SIZE),
    ];
    stroke_path(&points, 178.0, rgba(28, 48, 39, 170));
    stroke_path(&points, 166.0, col(103, 127, 91));
    stroke_path(&points, 153.0, col(42, 105, 112));
    stroke_path(&points, 137.0, col(31, 133, 157));
    stroke_path(&points, 105.0, col(37, 153, 177));
    stroke_path(&points, 62.0, rgba(56, 166, 188, 110));
    let spacing = SIZE * 1.06 / 72.0;
    for i in 0..72 {
        let t = -SIZE * 0.03 + i as f32 * spacing + (time * 25.0) % spacing;
        let bend = (t / SIZE * 12.0).sin() * SIZE * 0.011;
        let p = vec2(t + bend, t - bend);
        if !visible(center, p, 70.0) {
            continue;
        }
        let offset = (hash(i, 3, 70) - 0.5) * 96.0;
        let q = p + vec2(offset, -offset);
        let length = 15.0 + hash(i, 8, 72) * 16.0;
        draw_line(
            q.x - length * 0.55,
            q.y + length * 0.55,
            q.x + length,
            q.y - length,
            4.0,
            rgba(119, 231, 238, 165),
        );
        draw_line(
            q.x - length * 0.35,
            q.y + length * 0.35 - 1.0,
            q.x + length * 0.8,
            q.y - length * 0.8 - 1.0,
            1.7,
            rgba(224, 255, 242, 220),
        );
        if i % 3 == 0 {
            let glint = q + vec2(8.0, 8.0);
            diamond(glint, 3.0, 6.0, rgba(210, 255, 244, 190));
        }
        if i % 6 == 0 {
            for s in [-1.0, 1.0] {
                let bank = p + vec2(78.0 * s, -78.0 * s);
                draw_circle(bank.x, bank.y, 4.0, rgba(190, 224, 185, 115));
            }
        }
    }
    for p in [LANES[0][2], LANES[1][2], LANES[2][2]] {
        if visible(center, p, 170.0) {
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
    for end in [-1.0, 1.0] {
        for s in [-1.0, 1.0] {
            let q = p + d * (end * 94.0) + side * (s * 52.0);
            draw_rectangle(q.x - 4.0, q.y - 19.0, 8.0, 21.0, col(104, 105, 86));
            diamond(q + vec2(0.0, -22.0), 6.0, 9.0, col(190, 174, 124));
            diamond(q + vec2(0.0, -24.0), 3.0, 5.0, col(130, 232, 213));
        }
    }
    diamond(p + vec2(0.0, -2.0), 15.0, 8.0, rgba(90, 104, 86, 130));
    diamond(p + vec2(0.0, -3.0), 9.0, 5.0, col(203, 188, 137));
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
    draw_circle_lines(
        p.x,
        p.y - 8.0,
        124.0,
        3.0,
        rgba(accent.r as u8, accent.g as u8, accent.b as u8, 90),
    );
    draw_circle_lines(p.x, p.y - 8.0, 91.0, 2.0, rgba(197, 190, 142, 95));
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        let q = p + vec2(d.x * 128.0, d.y * 128.0 - 8.0);
        diamond(q, 5.0, 10.0, col(195, 178, 124));
        diamond(q, 2.5, 6.0, accent);
    }
    for i in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + i as f32 * std::f32::consts::FRAC_PI_2;
        let q = p + vec2(a.cos() * 151.0, a.sin() * 151.0 - 8.0);
        draw_ellipse(q.x + 4.0, q.y + 4.0, 14.0, 5.0, 0.0, rgba(14, 29, 28, 110));
        draw_rectangle(q.x - 7.0, q.y - 35.0, 14.0, 35.0, col(87, 94, 82));
        draw_rectangle(q.x - 5.0, q.y - 34.0, 4.0, 29.0, col(157, 148, 112));
        diamond(q + vec2(0.0, -40.0), 9.0, 14.0, col(116, 112, 91));
        diamond(q + vec2(0.0, -42.0), 4.0, 8.0, accent);
        draw_circle(q.x, q.y - 42.0, 15.0, translucent(accent, 0.09));
    }
    draw_circle(
        p.x,
        p.y - 8.0,
        78.0 + (time * 1.5).sin() * 2.0,
        rgba(25, 46, 46, 170),
    );
}
fn landmark_position(lane: usize, node: usize) -> Vec2 {
    let anchor = LANES[lane][node];
    let d = (LANES[lane][node + 1] - LANES[lane][node - 1]).normalize();
    let side = vec2(-d.y, d.x);
    let toward_center = vec2(SIZE * 0.5, SIZE * 0.5) - anchor;
    let dot = side.dot(toward_center);
    let sign = if dot.abs() < 1.0 {
        if node == 1 {
            1.0
        } else {
            -1.0
        }
    } else {
        dot.signum()
    };
    anchor + side * sign * (128.0 + lane as f32 * 7.0)
}
fn landmarks(center: Vec2, time: f32) {
    for lane in 0..LANES.len() {
        for node in [1, 3] {
            let p = landmark_position(lane, node);
            if visible(center, p, 130.0) {
                lane_landmark(p, lane, if node == 1 { 1.0 } else { -1.0 }, time);
            }
        }
    }
}

pub fn terrain(time: f32, center: Vec2) {
    draw_rectangle(
        center.x - 1240.0,
        center.y - 810.0,
        2480.0,
        1620.0,
        col(31, 57, 44),
    );
    draw_rectangle(0.0, 0.0, SIZE, SIZE, col(61, 99, 58));

    let min_x = ((center.x - 1200.0).max(0.0) / 110.0) as i32 - 1;
    let max_x = ((center.x + 1200.0).min(SIZE) / 110.0) as i32 + 1;
    let min_y = ((center.y - 780.0).max(0.0) / 110.0) as i32 - 1;
    let max_y = ((center.y + 780.0).min(SIZE) / 110.0) as i32 + 1;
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
    let tree_max_x = ((center.x + 1240.0).min(SIZE) / 175.0) as i32 + 1;
    let tree_min_y = ((center.y - 810.0).max(0.0) / 175.0) as i32 - 1;
    let tree_max_y = ((center.y + 810.0).min(SIZE) / 175.0) as i32 + 1;
    for iy in tree_min_y..=tree_max_y {
        for ix in tree_min_x..=tree_max_x {
            let n = hash(ix, iy, 101);
            let p = vec2(
                ix as f32 * 175.0 + n * 105.0,
                iy as f32 * 175.0 + hash(ix, iy, 102) * 105.0,
            );
            if p.x < 65.0 || p.y < 65.0 || p.x > SIZE - 65.0 || p.y > SIZE - 65.0 {
                continue;
            }
            if !visible(center, p, 130.0)
                || (p.x - p.y).abs() < 165.0
                || lane_distance(p) < 128.0
                || BASES.iter().any(|b| b.distance(p) < 265.0)
                || (0..LANES.len()).any(|lane| {
                    [1, 3]
                        .iter()
                        .any(|&node| landmark_position(lane, node).distance(p) < 115.0)
                })
            {
                continue;
            }
            if n > 0.3 {
                forest_cluster(p, 43.0 + hash(ix, iy, 103) * 25.0, ix * 71 + iy, n);
                if n > 0.87 {
                    mushroom(p + vec2(-47.0, 30.0), 13.0, ix * 89 + iy);
                }
            } else if n > 0.15 {
                rock(p, 13.0 + n * 23.0, ix * 51 + iy);
                if n > 0.24 {
                    broadleaf(p + vec2(31.0, 18.0), 29.0, ix * 83 - iy);
                }
            }
        }
    }

    landmarks(center, time);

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

    let border_count = (SIZE / 110.0).ceil() as i32;
    for i in 0..border_count {
        let t = (i as f32 + 0.5) * SIZE / border_count as f32;
        for p in [
            vec2(t, 25.0),
            vec2(SIZE - 25.0, t),
            vec2(t, SIZE - 20.0),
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
    draw_ellipse(p.x, p.y + 1.0, 48.0, 19.0, 0.0, col(53, 65, 61));
    draw_ellipse(p.x, p.y - 2.0, 43.0, 16.0, 0.0, col(128, 124, 98));
    draw_ellipse(p.x, p.y - 4.0, 36.0, 12.0, 0.0, col(75, 88, 77));
    for s in [-1.0, 1.0] {
        let q = p + vec2(s * 34.0, -3.0);
        draw_triangle(
            q + vec2(-8.0, 0.0),
            q + vec2(0.0, -48.0),
            q + vec2(9.0, 0.0),
            col(105, 108, 88),
        );
        diamond(q + vec2(0.0, -45.0), 5.0, 9.0, col(183, 163, 112));
    }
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
    for s in [-1.0, 1.0] {
        let q = p + vec2(s * 23.0, -48.0);
        diamond(q, 4.0, 9.0, col(45, 64, 60));
        diamond(q + vec2(0.0, -1.0), 2.0, 5.0, accent);
        draw_line(
            p.x + s * 29.0,
            p.y - 78.0,
            p.x + s * 29.0,
            p.y - 87.0,
            3.0,
            col(211, 182, 117),
        );
    }
    draw_line(
        p.x - 36.0,
        p.y - 92.0,
        p.x + 36.0,
        p.y - 92.0,
        3.0,
        col(203, 179, 119),
    );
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

pub fn unit(u: &Unit, time: f32, selected: bool, attack: f32) {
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
        Kind::Hero(h) => crate::sprites::hero(u, h.min(2), time, attack),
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
