//! Pre-rendered 3D sprites (baked from CC0 KayKit models, see scripts/sprites).
use crate::contract::*;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

// ------------------------------------------------------------ baked sprites
// Hero atlases are pre-rendered from CC0 KayKit models (see scripts/sprites).
// Layout: 160px cells, 12 columns; frame k, direction d sits at
// column k % 12, row (k / 12) * 8 + d. Frames: 0..4 idle, 4..14 run, 14..24 attack.
// Direction 0 faces screen-up and advances clockwise in 45 degree steps.
const CELL: f32 = 160.0;
const HERO_SPRITE: f32 = 132.0;

struct Sprites {
    heroes: [Texture2D; 3],
}
impl Sprites {
    fn load() -> Self {
        let tex = |bytes: &[u8]| {
            let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            t.set_filter(FilterMode::Linear);
            t
        };
        Sprites {
            heroes: [
                tex(include_bytes!("../assets/heroes/hero0.png")),
                tex(include_bytes!("../assets/heroes/hero1.png")),
                tex(include_bytes!("../assets/heroes/hero2.png")),
            ],
        }
    }
}
thread_local! {
    static SPRITES: Sprites = Sprites::load();
    /// Per-unit motion memory: last position, distance walked, seconds since last step.
    static MOTION: RefCell<HashMap<usize, (Vec2, f32, f32)>> = RefCell::new(HashMap::new());
}

/// Direction index (0 = up, clockwise) for a screen-space facing vector.
fn direction8(f: Vec2) -> usize {
    if f.length_squared() < 1e-4 {
        return 4;
    }
    let a = f.y.atan2(f.x) + std::f32::consts::FRAC_PI_2;
    ((a / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize
}

/// Returns (is moving, distance walked) for the unit, updating the motion memory.
fn motion(u: &Unit) -> (bool, f32) {
    MOTION.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4000 {
            m.clear();
        }
        let e = m.entry(u.id).or_insert((u.pos, 0.0, 1.0));
        let step = e.0.distance(u.pos);
        if step > 0.05 && step < 80.0 {
            e.1 += step;
            e.2 = 0.0;
        } else {
            e.2 += get_frame_time();
        }
        e.0 = u.pos;
        (e.2 < 0.12, e.1)
    })
}

fn sprite_frame(tex: &Texture2D, frame: usize, dir: usize, at: Vec2, size: f32, tint: Color) {
    let src = Rect::new(
        (frame % 12) as f32 * CELL,
        ((frame / 12) * 8 + dir) as f32 * CELL,
        CELL,
        CELL,
    );
    // Feet sit at (0.5, 0.72) of each cell.
    draw_texture_ex(
        tex,
        at.x - size * 0.5,
        at.y - size * 0.72,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(src),
            ..Default::default()
        },
    );
}

pub fn hero(u: &Unit, hero: usize, time: f32, attack: f32) {
    let (moving, walked) = motion(u);
    let frame = if attack >= 0.0 {
        // Start just before the strike so the hit lands on the swing.
        14 + 2 + ((attack * 8.0) as usize).min(7)
    } else if moving {
        4 + ((walked / 17.0) as usize) % 10
    } else {
        ((time * 5.0 + u.id as f32 * 0.37) as usize) % 4
    };
    let accent = if u.team == 0 { Color::from_rgba(33, 205, 190, 255) } else { Color::from_rgba(238, 77, 86, 255) };
    draw_ellipse(
        u.pos.x + 6.0,
        u.pos.y + 4.0,
        27.0,
        10.0,
        0.0,
        Color::from_rgba(8, 14, 18, 135),
    );
    draw_ellipse_lines(
        u.pos.x,
        u.pos.y + 1.0,
        25.0,
        10.5,
        0.0,
        3.0,
        accent.with_alpha(0.85),
    );
    draw_ellipse(
        u.pos.x,
        u.pos.y + 1.0,
        24.0,
        10.0,
        0.0,
        accent.with_alpha(0.16),
    );
    SPRITES.with(|s| {
        sprite_frame(
            &s.heroes[hero],
            frame,
            direction8(u.facing),
            u.pos,
            HERO_SPRITE,
            WHITE,
        )
    });
}


