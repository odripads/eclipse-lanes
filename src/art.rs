// The flat ground pass runs before units. Tall scenery is exposed through
// props_in_view/draw_prop so the main renderer can merge it into the unit Y-sort.
use crate::contract::*;
use macroquad::prelude::*;

#[allow(unused_imports)]
pub use crate::terrain::{draw_prop, props_in_view, terrain, Prop};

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
    match team {
        0 => col(33, 205, 190),
        1 => col(238, 77, 86),
        _ => col(214, 166, 88),
    }
}
fn team_dark(team: usize) -> Color {
    match team {
        0 => col(12, 91, 91),
        1 => col(116, 28, 46),
        _ => col(104, 72, 34),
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

pub fn unit(u: &Unit, time: f32, selected: bool, _attack: f32) {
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
        Kind::Hero(_) => {} // heroes always come from sprites.rs
        Kind::Melee => minion(u, time, false),
        Kind::Ranged => minion(u, time, true),
        Kind::Tower => tower(u, time),
        Kind::Core => core(u, time),
        Kind::Ward => ward(u, time),
        Kind::Neutral(n) => minion(u, time, eclipse_lanes::sim::NEUTRALS[n].missile > 0.),
        Kind::Boss => minion(u, time, false),
        Kind::Courier => courier(u, time),
    }
}

/// A Watchlight: a lantern of the team's colour on a slim staff, its glow breathing.
fn ward(u: &Unit, time: f32) {
    let p = u.pos;
    let glow = 0.5 + 0.5 * (time * 2.2 + u.id as f32).sin();
    let accent = team_col(u.team);
    shadow(u, 8.0, 3.5);
    draw_ellipse(
        p.x,
        p.y + 1.0,
        13.0 + 3.0 * glow,
        5.5 + glow,
        0.0,
        translucent(accent, 0.18),
    );
    draw_line(p.x, p.y, p.x, p.y - 34.0, 3.0, col(74, 58, 44));
    draw_line(
        p.x - 6.0,
        p.y - 32.0,
        p.x + 6.0,
        p.y - 32.0,
        2.0,
        col(96, 78, 58),
    );
    draw_circle(
        p.x,
        p.y - 40.0,
        10.0 + 2.0 * glow,
        translucent(accent, 0.22),
    );
    diamond(vec2(p.x, p.y - 40.0), 5.5, 8.5, team_dark(u.team));
    diamond(vec2(p.x, p.y - 41.0), 3.5, 6.0, accent);
    draw_circle(p.x - 1.0, p.y - 43.0, 1.6, rgba(255, 255, 240, 220));
}

/// The courier: a lantern-wisp in team colours, bobbing above its shadow.
fn courier(u: &Unit, time: f32) {
    let bob = (time * 3.1 + u.id as f32).sin() * 3.0;
    let p = |x: f32, y: f32| local(u, x, y);
    shadow(u, 12.0, 4.5);
    let accent = team_col(u.team);
    let dark = team_dark(u.team);
    let c = p(0.0, -30.0 + bob);
    draw_circle(c.x, c.y, 13.0, dark.with_alpha(0.55));
    draw_circle(c.x, c.y, 9.0, accent);
    draw_circle(c.x - 2.5, c.y - 2.5, 3.5, col(255, 246, 214));
    // a pack strapped under it
    let b = p(0.0, -16.0 + bob);
    draw_rectangle(b.x - 6.0, b.y - 4.0, 12.0, 8.0, col(112, 82, 52));
    draw_line(b.x, b.y - 4.0, c.x, c.y + 8.0, 1.5, col(70, 52, 34));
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
