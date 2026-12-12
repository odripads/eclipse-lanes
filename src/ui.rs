use super::*;
pub const GOLD: Color = color_u8!(235, 195, 124, 255);
pub const INK: Color = color_u8!(10, 20, 29, 247);
pub const LIGHT: Color = color_u8!(248, 242, 218, 255);
pub const SOFT: Color = color_u8!(162, 188, 195, 255);
pub const TEAM: [Color; 2] = [color_u8!(76, 231, 196, 255), color_u8!(255, 101, 99, 255)];
pub const ACC: [Color; 3] = [
    color_u8!(199, 158, 255, 255),
    GOLD,
    color_u8!(103, 218, 248, 255),
];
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
}
impl Ui {
    pub fn new() -> Self {
        Self {
            mouse: Vec2::ZERO,
            body: load_ttf_font_from_bytes(include_bytes!("../assets/body.ttf")).unwrap(),
            title: load_ttf_font_from_bytes(include_bytes!("../assets/display.ttf")).unwrap(),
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
    pub fn menu(&self, h: &mut usize, t: f32, practice: &mut bool) -> bool {
        let m = self.mouse;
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
        self.title("ECLIPSE", 720., 158., 94., LIGHT);
        self.mid("T H E    S U N D E R E D    V A L E", 720., 265., 17., GOLD);
        self.mid("Choose your champion", 720., 300., 22., LIGHT);
        for i in 0..3 {
            let x = 406. + 314. * i as f32;
            let r = Rect::new(x - 145., 318., 290., 327.);
            let hover = r.contains(m);
            if (hover && is_mouse_button_pressed(MouseButton::Left))
                || is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3][i])
            {
                *h = i;
            }
            let a = ACC[i];
            panel(
                r,
                INK,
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
            for j in 0..18 {
                draw_circle(x, 427., 94. - j as f32 * 4., a.with_alpha(0.012));
            }
            draw_circle_lines(x, 427., 84., 1., a.with_alpha(0.45));
            art::portrait(i, vec2(x, 427.), 1.55);
            self.title(HEROES[i], x, 554., 35., LIGHT);
            self.mid(["MARKSMAN", "VANGUARD", "ARCANIST"][i], x, 586., 17., a);
            self.mid(
                [
                    "Kite foes from a distance",
                    "Lead the charge",
                    "Control the battlefield",
                ][i],
                x,
                619.,
                18.,
                SOFT,
            );
        }
        self.mid(
            "Break the enemy towers and destroy their core.   •   5 vs 5   /   Offline bots",
            720.,
            697.,
            21.,
            LIGHT,
        );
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
            "1 – 3    Select champion          •          Esc    Quit",
            720.,
            870.,
            18.,
            SOFT,
        );
        start || is_key_pressed(KeyCode::Enter)
    }
}
