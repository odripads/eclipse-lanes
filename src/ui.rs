use super::*;
pub const GOLD: Color = color_u8!(235, 195, 124, 255);
pub const INK: Color = color_u8!(10, 20, 29, 247);
pub const LIGHT: Color = color_u8!(248, 242, 218, 255);
pub const SOFT: Color = color_u8!(162, 188, 195, 255);
/// Dawn, Dusk, and the jungle's neutral creatures (a warm ochre).
pub const TEAM: [Color; 3] = [
    color_u8!(76, 231, 196, 255),
    color_u8!(255, 101, 99, 255),
    color_u8!(222, 172, 92, 255),
];
/// Accent colour per hero (`HEROES` order).
pub const ACC: [Color; 16] = [
    color_u8!(199, 158, 255, 255), // Windra: violet
    GOLD,                          // Svardan: gold
    color_u8!(103, 218, 248, 255), // Rylith: cyan
    color_u8!(196, 154, 108, 255), // Tor: stone
    color_u8!(236, 104, 180, 255), // Mortessa: magenta
    color_u8!(255, 128, 56, 255),  // Embra: flame
    color_u8!(124, 206, 104, 255), // Sylvarch: leaf
    color_u8!(232, 64, 60, 255),   // Mogrul: blood
    color_u8!(96, 222, 190, 255),  // Malvessa: spectral teal
    color_u8!(205, 212, 224, 255), // Kardun: steel
    color_u8!(120, 150, 255, 255), // Shendra: storm blue
    color_u8!(255, 176, 72, 255),  // Tresdar: ember
    color_u8!(255, 156, 204, 255), // Vitrael: rose glass
    color_u8!(250, 226, 120, 255), // Dazelle: bell gold
    color_u8!(150, 230, 90, 255),  // Bramgar: spirit green
    color_u8!(150, 120, 230, 255), // Vespera: grave violet
];
/// One-line pitch per hero for the select screen.
pub const PITCH: [&str; 16] = [
    "Shackle them to a tree, then loose the arrows",
    "Hurl the hammer and cleave the crowd",
    "Freeze them in place and keep the lane",
    "Toss the foe and stun the line",
    "Strike through a foe and mark for death",
    "Light the array and burn the stunned",
    "Root, heal and guard the grove",
    "Call them in and cull the weak",
    "Hex, spike and haunt",
    "Shrapnel the lane from across the map",
    "Missile the foe, then swap into the fight",
    "Duel the lone hero and grow with every win",
    "Wall off the field and cage the fight",
    "Grave the dying ally and heal the fight",
    "Send the bear down one lane and roar in the other",
    "Steal their speed, bank their souls, drop the stone",
];
const PICK_KEYS: [KeyCode; 10] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Key0,
];

/// Hero portrait in a round frame of radius ~51 × `s` around `p`. The first
/// three heroes have painted busts; the rest wear a heraldic emblem until
/// their art lands.
pub fn portrait(hero: usize, p: Vec2, s: f32) {
    if hero < 3 {
        art::portrait(hero, p, s);
        return;
    }
    let a = ACC[hero % ACC.len()];
    let dark = Color::new(a.r * 0.32, a.g * 0.32, a.b * 0.32, 1.);
    let mid = Color::new(a.r * 0.62, a.g * 0.62, a.b * 0.62, 1.);
    let at = |x: f32, y: f32| p + vec2(x, y) * s;
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color| {
        draw_triangle(at(a.0, a.1), at(b.0, b.1), at(c.0, c.1), col)
    };
    let circ = |x: f32, y: f32, r: f32, col: Color| {
        let q = at(x, y);
        draw_circle(q.x, q.y, r * s, col)
    };
    let line = |a: (f32, f32), b: (f32, f32), w: f32, col: Color| {
        let (a, b) = (at(a.0, a.1), at(b.0, b.1));
        draw_line(a.x, a.y, b.x, b.y, w * s, col)
    };
    // frame
    circ(0., 2., 51., Color::from_rgba(9, 17, 28, 180));
    circ(0., 0., 49., Color::from_rgba(31, 43, 53, 255));
    circ(0., -3., 44., dark);
    for i in 0..24 {
        let ang = i as f32 * std::f32::consts::TAU / 24.;
        let q = Vec2::from_angle(ang) * 48.;
        circ(
            q.x,
            q.y,
            if i % 3 == 0 { 1.7 } else { 0.8 },
            a.with_alpha(0.8),
        );
    }
    match hero {
        // Tor: a cracked boulder
        3 => {
            let pts: Vec<(f32, f32)> = (0..9)
                .map(|k| {
                    let ang = k as f32 * std::f32::consts::TAU / 9. + 0.3;
                    let r = 29. + [3., -4., 5., -2., 4., -5., 2., -3., 1.][k];
                    (ang.cos() * r, ang.sin() * r * 0.86 + 2.)
                })
                .collect();
            for k in 0..9 {
                tri(
                    (0., 2.),
                    pts[k],
                    pts[(k + 1) % 9],
                    if k % 2 == 0 { mid } else { a },
                );
            }
            line((-12., -18.), (2., 0.), 2.4, dark);
            line((2., 0.), (-4., 18.), 2.4, dark);
            line((2., 0.), (19., 6.), 2.4, dark);
            circ(-30., 30., 5., mid);
            circ(31., 27., 4., mid);
        }
        // Mortessa: crossed daggers over a crescent of smoke
        4 => {
            circ(0., 4., 25., a.with_alpha(0.22));
            circ(8., -1., 22., dark);
            for d in [-1f32, 1.] {
                let tip = (d * 24., -28.);
                let hilt = (-d * 15., 18.);
                tri(
                    tip,
                    (hilt.0 - 4., hilt.1 - 5. * d),
                    (hilt.0 + 4., hilt.1 + 5. * d),
                    LIGHT,
                );
                line(
                    (hilt.0 - 9. * d, hilt.1 - 5.),
                    (hilt.0 + 5. * d, hilt.1 + 9.),
                    3.,
                    a,
                );
                line(hilt, (hilt.0 - 7. * d, hilt.1 + 10.), 4., mid);
            }
            circ(0., 30., 3., Color::from_rgba(130, 230, 110, 255));
        }
        // Embra: a three-tongued flame
        5 => {
            let fire = [
                (a, 30., 0.),
                (Color::from_rgba(255, 186, 72, 255), 21., 4.),
                (Color::from_rgba(255, 238, 170, 255), 11., 9.),
            ];
            for (c, h, lift) in fire {
                circ(0., 14. + lift * 0.4, h * 0.72, c);
                tri((-h * 0.72, 14.), (0., -h * 1.25 + lift), (h * 0.72, 14.), c);
                tri((-h * 0.7, 8.), (-h * 0.9, -h * 0.5), (-h * 0.1, 4.), c);
                tri((h * 0.7, 8.), (h * 0.9, -h * 0.45), (h * 0.1, 4.), c);
            }
        }
        // Sylvarch: an oak leaf over a sapling
        6 => {
            line((0., 32.), (0., -4.), 4., Color::from_rgba(120, 86, 52, 255));
            for k in 0..5 {
                let y = -26. + k as f32 * 9.;
                let w = [9., 15., 18., 15., 10.][k];
                let q = at(0., y);
                draw_ellipse(q.x - w * 0.45 * s, q.y, w * s * 0.6, 6. * s, 0.3, a);
                draw_ellipse(q.x + w * 0.45 * s, q.y, w * s * 0.6, 6. * s, -0.3, mid);
            }
            line((0., -30.), (0., 18.), 1.6, dark);
            circ(-17., 30., 4., a);
            circ(16., 31., 3., a);
        }
        // Mogrul: a double-bitted axe
        7 => {
            line(
                (-20., 30.),
                (16., -28.),
                5.,
                Color::from_rgba(110, 72, 44, 255),
            );
            let head = at(9., -17.);
            let dir = vec2(36., -58.).normalize();
            let side = vec2(-dir.y, dir.x);
            for d in [-1f32, 1.] {
                let c = head + side * d * 20. * s;
                draw_circle(c.x, c.y, 13. * s, if d < 0. { a } else { mid });
                draw_triangle(
                    head,
                    c + dir * 13. * s,
                    c - dir * 13. * s,
                    LIGHT.with_alpha(0.9),
                );
            }
            draw_circle(head.x, head.y, 5. * s, dark);
            circ(-21., 31., 4., a);
        }
        // Malvessa: a skull under a waning moon
        8 => {
            circ(0., -20., 14., a.with_alpha(0.85));
            circ(6., -24., 12., dark);
            circ(0., 10., 17., LIGHT.with_alpha(0.92));
            tri((-10., 20.), (10., 20.), (0., 31.), LIGHT.with_alpha(0.92));
            circ(-6., 9., 4.5, dark);
            circ(6., 9., 4.5, dark);
            tri((-2., 18.), (2., 18.), (0., 14.), dark);
            for k in 0..3 {
                let x = -26. + k as f32 * 26.;
                circ(x, 34. - (k % 2) as f32 * 4., 3., a.with_alpha(0.7));
            }
        }
        // Kardun: a mortar barrel on its carriage
        _ => {
            let brass = Color::from_rgba(214, 170, 92, 255);
            let barrel = |w: f32, col: Color| line((-18., 12.), (16., -18.), w, col);
            barrel(20., mid);
            barrel(14., a);
            circ(18., -20., 9., dark);
            circ(18., -20., 6., Color::from_rgba(20, 20, 24, 255));
            line((-4., -5.), (-1., -1.), 20., brass);
            circ(-14., 24., 11., brass);
            circ(-14., 24., 5., dark);
            line((-30., 32.), (24., 32.), 5., mid);
            circ(27., -33., 3., brass);
        }
    }
}

pub fn panel(r: Rect, c: Color, line: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., line);
}
pub fn diamond(p: Vec2, r: f32, c: Color) {
    draw_poly(p.x, p.y, 4, r, 0., c)
}
pub fn bar(r: Rect, t: f32, c: Color) {
    draw_rectangle(r.x - 1., r.y - 1., r.w + 2., r.h + 2., INK);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_hex(0x263a44));
    draw_rectangle(r.x, r.y, r.w * t.clamp(0., 1.), r.h, c);
}
pub struct Ui {
    pub mouse: Vec2,
    body: Font,
    title: Font,
    /// The painted key art, decoded after the first frame (`keyart::KeyArt::load`).
    pub art: crate::keyart::KeyArt,
}
impl Ui {
    pub fn new() -> Self {
        Self {
            mouse: Vec2::ZERO,
            body: load_ttf_font_from_bytes(include_bytes!("../assets/body.ttf")).unwrap(),
            title: load_ttf_font_from_bytes(include_bytes!("../assets/display.ttf")).unwrap(),
            art: Default::default(),
        }
    }
    fn label(
        &self,
        s: &str,
        x: f32,
        y: f32,
        size: f32,
        c: Color,
        center: bool,
        title: bool,
        width: f32,
    ) {
        let f = Some(if title { &self.title } else { &self.body });
        let fs = (size * 1.5).round() as u16;
        let w = measure_text(s, f, fs, size / fs as f32).width;
        let scale = (width / w).min(1.);
        draw_text_ex(
            s,
            x - if center { w * scale * 0.5 } else { 0. },
            y,
            TextParams {
                font: f,
                font_size: fs,
                font_scale: size / fs as f32 * scale,
                color: c,
                ..Default::default()
            },
        );
    }
    pub fn text(&self, s: &str, x: f32, y: f32, z: f32, c: Color) {
        self.label(s, x, y, z, c, false, false, 1500.)
    }
    pub fn mid(&self, s: &str, x: f32, y: f32, z: f32, c: Color) {
        self.label(s, x, y, z, c, true, false, 1500.)
    }
    pub fn title(&self, s: &str, x: f32, y: f32, z: f32, c: Color) {
        self.label(s, x, y, z, c, true, true, 1400.)
    }
    /// Left-aligned, in the display font (tooltip names).
    pub fn heading(&self, s: &str, x: f32, y: f32, z: f32, c: Color) {
        self.label(s, x, y, z, c, false, true, 1400.)
    }
    /// How wide `s` sets in the body font at size `z`.
    pub fn width(&self, s: &str, z: f32) -> f32 {
        let fs = (z * 1.5).round() as u16;
        measure_text(s, Some(&self.body), fs, z / fs as f32).width
    }
    pub fn fit(&self, s: &str, x: f32, y: f32, z: f32, c: Color, w: f32) {
        self.label(s, x, y, z, c, true, false, w)
    }
    pub fn button(&self, r: Rect, s: &str, primary: bool) -> bool {
        let over = r.contains(self.mouse);
        let fill = match (primary, over) {
            (true, true) => LIGHT,
            (true, false) => GOLD,
            (false, true) => Color::from_hex(0x253c47),
            _ => INK,
        };
        panel(
            r,
            fill,
            if over || primary {
                GOLD
            } else {
                SOFT.with_alpha(0.5)
            },
        );
        self.mid(
            s,
            r.center().x,
            r.center().y + 7.,
            21.,
            if primary { INK } else { LIGHT },
        );
        over && is_mouse_button_pressed(MouseButton::Left)
    }
    /// The select screen's backdrop when the key art is missing: sky, stars, the
    /// eclipse and four ridges.
    fn procedural_backdrop(&self, t: f32) {
        for i in 0..100 {
            let a = i as f32 / 100.;
            draw_rectangle(
                0.,
                a * 900.,
                1440.,
                10.,
                Color::new(0.025 + a * 0.1, 0.069 + a * 0.22, 0.122 + a * 0.21, 1.),
            );
        }
        for i in 0..180 {
            let x = (i * 8731 % 1440) as f32;
            let y = (i * 397 % 580) as f32;
            draw_circle(
                x,
                y,
                if i % 7 == 0 { 1.6 } else { 0.9 },
                LIGHT.with_alpha(0.4 + 0.3 * (t + i as f32).sin()),
            );
        }
        for i in (1..70).rev() {
            draw_circle(720., 135., 93. + i as f32 * 3., GOLD.with_alpha(0.009));
        }
        draw_circle(720., 135., 97., GOLD);
        draw_circle(718., 131., 95., Color::from_hex(0x0b1824));
        draw_circle_lines(720., 135., 108., 1., GOLD.with_alpha(0.55));
        for layer in 0..4 {
            let l = layer as f32;
            let ridge = |x: f32| {
                390. + l * 105. - (x - 720.).abs() * 0.24
                    + 62. * (x * 0.013 + l * 3.).sin()
                    + 22. * (x * 0.054 + l).sin()
                    + 9. * (x * 0.19).sin()
            };
            let col = Color::new(0.08 - l * 0.018, 0.20 - l * 0.04, 0.24 - l * 0.045, 1.);
            for j in 0..180 {
                let x = j as f32 * 8.;
                let y = ridge(x);
                let y2 = ridge(x + 8.);
                draw_triangle(vec2(x, y), vec2(x + 8., y2), vec2(x, 910.), col);
                draw_triangle(vec2(x + 8., y2), vec2(x + 8., 910.), vec2(x, 910.), col);
                if layer > 1 {
                    let h = 15. + (j * 73 % 51) as f32;
                    draw_triangle(
                        vec2(x - 12., y + 23.),
                        vec2(x, y - h),
                        vec2(x + 12., y + 23.),
                        col,
                    );
                }
            }
        }
    }
    pub fn menu(&self, h: &mut usize, t: f32, practice: &mut bool) -> bool {
        let m = self.mouse;
        if let Some(bg) = &self.art.menu {
            // the vale at eclipse, darkened behind the title, the cards and the buttons
            crate::keyart::cover(bg, Rect::new(0., 0., 1440., 900.), vec2(0.5, 0.45), WHITE);
            let ink = Color::new(0.012, 0.02, 0.035, 1.);
            crate::keyart::shade(Rect::new(0., 0., 1440., 320.), ink, 0.74, 0.5);
            draw_rectangle(0., 320., 1440., 340., ink.with_alpha(0.5));
            crate::keyart::shade(Rect::new(0., 660., 1440., 240.), ink, 0.5, 0.88);
        } else {
            self.procedural_backdrop(t);
        }
        self.title("ECLIPSE", 720., 158., 94., LIGHT);
        self.mid("T H E    S U N D E R E D    V A L E", 720., 265., 17., GOLD);
        self.mid(
            "Choose your hero    •    the other nine fill both teams",
            720.,
            300.,
            21.,
            LIGHT,
        );
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        for i in 0..HEROES.len() {
            // two rows of seven cards
            let x = 138. + 194. * (i % 7) as f32;
            let top = 314. + 176. * (i / 7) as f32;
            let r = Rect::new(x - 93., top, 186., 166.);
            let hover = r.contains(m);
            // 1-9 and 0 pick the first ten heroes, Shift + 1-4 the rest
            let key = is_key_pressed(PICK_KEYS[i % 10]) && shift == (i >= 10);
            if (hover && is_mouse_button_pressed(MouseButton::Left)) || key {
                *h = i;
            }
            let a = ACC[i];
            panel(
                r,
                if *h == i {
                    Color::from_hex(0x13242f)
                } else {
                    INK
                },
                if *h == i {
                    a
                } else if hover {
                    LIGHT
                } else {
                    SOFT.with_alpha(0.35)
                },
            );
            if *h == i {
                draw_rectangle(r.x, r.y, r.w, 4., a);
                diamond(vec2(x, r.y), 8., a);
            }
            if let Some(card) = self.art.card(i) {
                // the hero's face from their splash, its foot fading into the card
                let art = Rect::new(r.x + 6., r.y + 6., r.w - 12., 112.);
                draw_texture_ex(
                    card,
                    art.x,
                    art.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(art.w, art.h)),
                        ..Default::default()
                    },
                );
                crate::keyart::shade(Rect::new(art.x, art.y + 64., art.w, 48.), INK, 0., 0.9);
                draw_rectangle(r.x + 6., r.y + 6., 24., 24., INK.with_alpha(0.75));
            } else {
                let c = vec2(x, top + 62.);
                for j in 0..12 {
                    draw_circle(c.x, c.y, 60. - j as f32 * 4., a.with_alpha(0.014));
                }
                portrait(i, c, 0.98);
            }
            self.mid(
                &if i < 10 {
                    format!("{}", (i + 1) % 10)
                } else {
                    format!("↑{}", i - 9)
                },
                r.x + 18.,
                top + 24.,
                15.,
                LIGHT,
            );
            self.title(HEROES[i], x, top + 137., 25., LIGHT);
            self.mid(&sim::ROLES[i].to_uppercase(), x, top + 157., 14., a);
        }
        let a = ACC[*h];
        self.mid(
            &format!("{}    •    {}", HEROES[*h], PITCH[*h]),
            720.,
            686.,
            21.,
            a,
        );
        // the kit: each ability's painted icon, key and name
        let names: Vec<String> = SPELLS[*h]
            .iter()
            .zip(["Q", "W", "E", "R"])
            .map(|(s, k)| format!("{k}  {}", s.0))
            .collect();
        let widths: Vec<f32> = names.iter().map(|n| 36. + self.width(n, 17.)).collect();
        let gap = 34.;
        let mut x = 720. - (widths.iter().sum::<f32>() + gap * 3.) * 0.5;
        for (slot, (name, w)) in names.iter().zip(&widths).enumerate() {
            crate::hud::spell_icon(*h, slot, Rect::new(x, 697., 26., 26.));
            self.text(name, x + 36., 717., 17., SOFT);
            x += w + gap;
        }
        if self.button(
            Rect::new(349., 738., 358., 62.),
            if *practice {
                "Practice    /    Change mode"
            } else {
                "Standard    /    Change mode"
            },
            false,
        ) {
            *practice = !*practice;
        }
        self.mid(
            if *practice {
                "Practice    •    Slower pace, 40% less incoming combat damage"
            } else {
                "Standard    •    Full speed and equal damage rules"
            },
            720.,
            831.,
            18.,
            GOLD,
        );
        let start = self.button(
            Rect::new(733., 738., 358., 62.),
            "Enter the Vale    [Enter]",
            true,
        );
        self.mid(
            "1 – 9, 0    Select hero     •     Break the towers, destroy the core     •     Esc    Quit",
            720.,
            870.,
            18.,
            SOFT,
        );
        start || is_key_pressed(KeyCode::Enter)
    }
}
