use crate::contract::{fountain as fountain_at, BASES, LANES, SIZE};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::time::Instant;

const CHUNK_WORLD: f32 = 800.0;
const CHUNK_PIXELS: u16 = 400;
const CHUNKS: usize = 6;
const FIELD_STEP: f32 = 16.0;
const FIELD_N: usize = (SIZE as usize / FIELD_STEP as usize) + 1;
const BUCKET_WORLD: f32 = 400.0;
const BUCKETS: usize = 12;
const PROPS_IN_TERRAIN: bool = false;
const CLIFF_HEIGHT: f32 = 60.0;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}
fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}
fn shade(c: Color, amount: f32) -> Color {
    Color::new(
        (c.r + amount).clamp(0.0, 1.0),
        (c.g + amount).clamp(0.0, 1.0),
        (c.b + amount).clamp(0.0, 1.0),
        c.a,
    )
}
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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
fn noise(x: f32, y: f32, salt: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash(ix, iy, salt);
    let b = hash(ix + 1, iy, salt);
    let c = hash(ix, iy + 1, salt);
    let d = hash(ix + 1, iy + 1, salt);
    (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy
}
fn fbm(x: f32, y: f32, salt: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 0.55;
    let mut frequency = 1.0;
    for octave in 0..4 {
        value += noise(x * frequency, y * frequency, salt + octave * 31) * amplitude;
        frequency *= 2.03;
        amplitude *= 0.47;
    }
    value / 1.036
}
fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}
fn path_distance(p: Vec2, path: &[Vec2]) -> f32 {
    let mut best = SIZE * 2.0;
    for pair in path.windows(2) {
        best = best.min(segment_distance(p, pair[0], pair[1]));
    }
    best
}
fn lane_distance(p: Vec2) -> f32 {
    let mut best = SIZE * 2.0;
    for lane in LANES {
        best = best.min(path_distance(p, &lane));
    }
    best
}

const RIVER: [Vec2; 9] = [
    vec2(-144.0, -144.0),
    vec2(528.0, 528.0),
    vec2(1200.0, 1104.0),
    vec2(1776.0, 1872.0),
    vec2(2400.0, 2400.0),
    vec2(2976.0, 2880.0),
    vec2(3648.0, 3576.0),
    vec2(4296.0, 4296.0),
    vec2(4944.0, 4944.0),
];
const TRAIL_SW_TOP: [Vec2; 5] = [
    vec2(450.0, 2475.0),
    vec2(650.0, 2570.0),
    vec2(810.0, 2820.0),
    vec2(1080.0, 3090.0),
    vec2(1360.0, 3440.0),
];
const TRAIL_SW_BOTTOM: [Vec2; 5] = [
    vec2(2325.0, 4350.0),
    vec2(2230.0, 4150.0),
    vec2(1980.0, 3990.0),
    vec2(1710.0, 3720.0),
    vec2(1360.0, 3440.0),
];
const TRAIL_NE_TOP: [Vec2; 5] = [
    vec2(2475.0, 450.0),
    vec2(2570.0, 650.0),
    vec2(2820.0, 810.0),
    vec2(3090.0, 1080.0),
    vec2(3440.0, 1360.0),
];
const TRAIL_NE_BOTTOM: [Vec2; 5] = [
    vec2(4350.0, 2325.0),
    vec2(4150.0, 2230.0),
    vec2(3990.0, 1980.0),
    vec2(3720.0, 1710.0),
    vec2(3440.0, 1360.0),
];
const TRAILS: [&[Vec2]; 4] = [
    &TRAIL_SW_TOP,
    &TRAIL_SW_BOTTOM,
    &TRAIL_NE_TOP,
    &TRAIL_NE_BOTTOM,
];
fn trail_distance(p: Vec2) -> f32 {
    let mut best = SIZE * 2.0;
    for trail in TRAILS {
        best = best.min(path_distance(p, trail));
    }
    best
}

// Footpaths into the jungle camps on Dawn's side (Dusk's mirror them across the
// river), from the side trails, the river and the mid lane.
const CAMP_PATH_RIVER_WEST: [Vec2; 4] = [
    vec2(810.0, 2820.0),
    vec2(1200.0, 2650.0),
    vec2(1600.0, 2300.0),
    vec2(1884.0, 1964.0),
];
const CAMP_PATH_LARGE_MID: [Vec2; 2] = [vec2(1200.0, 2650.0), vec2(1675.0, 3125.0)];
const CAMP_PATH_RIVER_SOUTH: [Vec2; 4] = [
    vec2(1980.0, 3990.0),
    vec2(2200.0, 3550.0),
    vec2(2600.0, 3150.0),
    vec2(2887.0, 2806.0),
];
const CAMP_PATH_MEDIUM_MID: [Vec2; 2] = [vec2(2600.0, 3150.0), vec2(2125.0, 2675.0)];
const CAMP_PATH_SMALL: [Vec2; 2] = [vec2(1700.0, 4000.0), vec2(1720.0, 4380.0)];
const CAMP_PATHS: [&[Vec2]; 5] = [
    &CAMP_PATH_RIVER_WEST,
    &CAMP_PATH_LARGE_MID,
    &CAMP_PATH_RIVER_SOUTH,
    &CAMP_PATH_MEDIUM_MID,
    &CAMP_PATH_SMALL,
];
/// The clearings the camps stand in (Dawn's side) and the river boss's pit:
/// centre and radius. Keep in step with `sim::CAMPS` and `sim::BOSS_PIT`.
const GLADES: [(Vec2, f32); 5] = [
    (vec2(1700.0, 4000.0), 215.0),
    (vec2(2600.0, 3150.0), 225.0),
    (vec2(2200.0, 3550.0), 225.0),
    (vec2(1200.0, 2650.0), 240.0),
    (vec2(1600.0, 2300.0), 240.0),
];
const BOSS_GLADE: (Vec2, f32) = (vec2(3700.0, 3700.0), 400.0);
/// Distance to the nearest camp footpath or out of the nearest camp clearing or
/// the boss pit (0 inside one). Trees, rocks and shrubs keep off these; the
/// ground height is the plateaus' business and doesn't change here.
fn camp_distance(p: Vec2) -> f32 {
    // Dusk's half mirrors Dawn's across the river (x = y)
    let q = if p.x > p.y { vec2(p.y, p.x) } else { p };
    let mut best = (p.distance(BOSS_GLADE.0) - BOSS_GLADE.1).max(0.0);
    for path in CAMP_PATHS {
        best = best.min(path_distance(q, path));
    }
    for (c, r) in GLADES {
        best = best.min((q.distance(c) - r).max(0.0));
    }
    best
}

#[derive(Clone, Copy)]
struct Plateau {
    center: Vec2,
    radii: Vec2,
    height: f32,
}
const PLATEAUS: [Plateau; 10] = [
    Plateau {
        center: vec2(930.0, 1990.0),
        radii: vec2(360.0, 260.0),
        height: 62.0,
    },
    Plateau {
        center: vec2(1990.0, 930.0),
        radii: vec2(260.0, 360.0),
        height: 62.0,
    },
    Plateau {
        center: vec2(1510.0, 1230.0),
        radii: vec2(280.0, 190.0),
        height: 44.0,
    },
    Plateau {
        center: vec2(1230.0, 1510.0),
        radii: vec2(190.0, 280.0),
        height: 44.0,
    },
    Plateau {
        center: vec2(2810.0, 3870.0),
        radii: vec2(360.0, 260.0),
        height: 62.0,
    },
    Plateau {
        center: vec2(3870.0, 2810.0),
        radii: vec2(260.0, 360.0),
        height: 62.0,
    },
    Plateau {
        center: vec2(3290.0, 3570.0),
        radii: vec2(280.0, 190.0),
        height: 44.0,
    },
    Plateau {
        center: vec2(3570.0, 3290.0),
        radii: vec2(190.0, 280.0),
        height: 44.0,
    },
    Plateau {
        center: vec2(840.0, 1180.0),
        radii: vec2(210.0, 300.0),
        height: 48.0,
    },
    Plateau {
        center: vec2(1180.0, 840.0),
        radii: vec2(300.0, 210.0),
        height: 48.0,
    },
];
fn elevation(p: Vec2) -> f32 {
    let edge = p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y);
    let border = 58.0 * (1.0 - smoothstep(28.0, 132.0, edge));
    let mut bases = 0.0f32;
    for base in BASES {
        bases = bases.max(46.0 * (1.0 - smoothstep(220.0, 305.0, p.distance(base))));
    }
    // each fountain stands on a terrace of its own behind the core
    for team in 0..2 {
        bases = bases.max(46.0 * (1.0 - smoothstep(130.0, 210.0, p.distance(fountain_at(team)))));
    }
    let lane_clear = smoothstep(92.0, 150.0, lane_distance(p));
    let river_clear = smoothstep(108.0, 158.0, path_distance(p, &RIVER));
    let trail_clear = smoothstep(34.0, 74.0, trail_distance(p));
    let mut jungle = 0.0f32;
    for plateau in PLATEAUS {
        let q = (p - plateau.center) / plateau.radii;
        let irregular = (noise(p.x * 0.018, p.y * 0.018, 301) - 0.5) * 0.16;
        let d = q.length() + irregular;
        jungle = jungle.max(plateau.height * (1.0 - smoothstep(0.94, 1.035, d)));
    }
    border
        .max(bases)
        .max(jungle * lane_clear * river_clear * trail_clear)
}

#[derive(Clone)]
struct Field {
    values: Vec<f32>,
}
impl Field {
    fn build(mut f: impl FnMut(Vec2) -> f32) -> Self {
        let mut values = vec![0.0; FIELD_N * FIELD_N];
        for y in 0..FIELD_N {
            for x in 0..FIELD_N {
                values[y * FIELD_N + x] = f(vec2(x as f32 * FIELD_STEP, y as f32 * FIELD_STEP));
            }
        }
        Self { values }
    }
    fn sample(&self, p: Vec2) -> f32 {
        let x = (p.x / FIELD_STEP).clamp(0.0, FIELD_N as f32 - 1.001);
        let y = (p.y / FIELD_STEP).clamp(0.0, FIELD_N as f32 - 1.001);
        let ix = x as usize;
        let iy = y as usize;
        let fx = x - ix as f32;
        let fy = y - iy as f32;
        let a = self.values[iy * FIELD_N + ix];
        let b = self.values[iy * FIELD_N + ix + 1];
        let c = self.values[(iy + 1) * FIELD_N + ix];
        let d = self.values[(iy + 1) * FIELD_N + ix + 1];
        (a + (b - a) * fx) + ((c + (d - c) * fx) - (a + (b - a) * fx)) * fy
    }
}
struct Fields {
    lane: Field,
    river: Field,
    trail: Field,
    height: Field,
    occlusion: Field,
}
impl Fields {
    fn new(props: &[Prop]) -> Self {
        let mut occlusion = Field::build(|_| 0.0);
        for prop in props {
            let radius = match prop.kind {
                PropKind::Tree(_) => prop.scale * 1.35,
                PropKind::Landmark(_, _) => 82.0,
                PropKind::Rock | PropKind::Shrub => prop.scale * 0.8,
            };
            let center = prop.pos + vec2(radius * 0.28, radius * 0.32);
            let rx = radius;
            let ry = radius * 0.64;
            let min_x = ((center.x - rx) / FIELD_STEP).floor().max(0.0) as usize;
            let max_x = ((center.x + rx) / FIELD_STEP)
                .ceil()
                .min(FIELD_N as f32 - 1.0) as usize;
            let min_y = ((center.y - ry) / FIELD_STEP).floor().max(0.0) as usize;
            let max_y = ((center.y + ry) / FIELD_STEP)
                .ceil()
                .min(FIELD_N as f32 - 1.0) as usize;
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let q = vec2(x as f32 * FIELD_STEP, y as f32 * FIELD_STEP) - center;
                    let d = (q.x * q.x / (rx * rx) + q.y * q.y / (ry * ry)).sqrt();
                    let amount = (1.0 - smoothstep(0.25, 1.15, d)) * 0.58;
                    let v = &mut occlusion.values[y * FIELD_N + x];
                    *v = (*v + amount * 0.62).min(0.72);
                }
            }
        }
        Self {
            lane: Field::build(lane_distance),
            river: Field::build(|p| path_distance(p, &RIVER)),
            trail: Field::build(|p| trail_distance(p).min(camp_distance(p) + 8.0)),
            height: Field::build(elevation),
            occlusion,
        }
    }
}

struct Chunk {
    texture: Texture2D,
    x: f32,
    y: f32,
}
struct Ground {
    chunks: Vec<Chunk>,
}
impl Ground {
    fn new(props: &[Prop]) -> Self {
        let fields = Fields::new(props);
        let mut chunks = Vec::with_capacity(CHUNKS * CHUNKS);
        for cy in 0..CHUNKS {
            for cx in 0..CHUNKS {
                let origin = vec2(cx as f32 * CHUNK_WORLD, cy as f32 * CHUNK_WORLD);
                let mut image = Image {
                    width: CHUNK_PIXELS,
                    height: CHUNK_PIXELS,
                    bytes: vec![0; CHUNK_PIXELS as usize * CHUNK_PIXELS as usize * 4],
                };
                for py in 0..CHUNK_PIXELS as usize {
                    for px in 0..CHUNK_PIXELS as usize {
                        let p = origin + vec2(px as f32 * 2.0 + 1.0, py as f32 * 2.0 + 1.0);
                        let c = ground_pixel(p, &fields);
                        let i = (py * CHUNK_PIXELS as usize + px) * 4;
                        image.bytes[i] = (c.r * 255.0 + 0.5) as u8;
                        image.bytes[i + 1] = (c.g * 255.0 + 0.5) as u8;
                        image.bytes[i + 2] = (c.b * 255.0 + 0.5) as u8;
                        image.bytes[i + 3] = 255;
                    }
                }
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                chunks.push(Chunk {
                    texture,
                    x: origin.x,
                    y: origin.y,
                });
            }
        }
        Self { chunks }
    }
    fn draw(&self, view: Rect) {
        for chunk in &self.chunks {
            if chunk.x > view.x + view.w
                || chunk.y > view.y + view.h
                || chunk.x + CHUNK_WORLD < view.x
                || chunk.y + CHUNK_WORLD < view.y
            {
                continue;
            }
            draw_texture_ex(
                &chunk.texture,
                chunk.x,
                chunk.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(Vec2::splat(CHUNK_WORLD)),
                    ..Default::default()
                },
            );
        }
    }
}

fn ground_pixel(p: Vec2, fields: &Fields) -> Color {
    let broad = fbm(p.x * 0.0019, p.y * 0.0019, 11);
    let middle = fbm(p.x * 0.009, p.y * 0.009, 17);
    let fine = noise(p.x * 0.11, p.y * 0.11, 23);
    let grain = hash(p.x as i32, p.y as i32, 29) - 0.5;
    let lush = rgb(61, 91, 53);
    let moss = rgb(74, 99, 57);
    let dry = rgb(103, 105, 65);
    let mut c = mix(lush, moss, smoothstep(0.25, 0.74, broad));
    c = mix(c, dry, smoothstep(0.57, 0.86, middle) * 0.58);
    let forest = fields.occlusion.sample(p);
    c = mix(c, rgb(38, 65, 45), forest * 0.72);
    let leaf_litter = smoothstep(0.58, 0.82, fbm(p.x * 0.027, p.y * 0.027, 37));
    c = mix(c, rgb(78, 75, 50), leaf_litter * forest * 0.32);

    let lane_d = fields.lane.sample(p);
    let trail_d = fields.trail.sample(p);
    let edge_warp = (noise(p.x * 0.036, p.y * 0.036, 43) - 0.5) * 16.0 + (middle - 0.5) * 15.0;
    let lane_mask = 1.0 - smoothstep(45.0 + edge_warp, 73.0 + edge_warp, lane_d);
    let trail_mask = (1.0 - smoothstep(23.0 + edge_warp * 0.4, 43.0, trail_d)) * 0.84;
    let path_mask = lane_mask.max(trail_mask);
    if path_mask > 0.001 {
        let path_noise = fbm(p.x * 0.026, p.y * 0.026, 47);
        let mut dirt = mix(rgb(105, 96, 69), rgb(142, 126, 88), path_noise);
        let worn = (1.0 - smoothstep(8.0, 48.0, lane_d)) * lane_mask;
        dirt = mix(dirt, rgb(151, 137, 99), worn * 0.30);
        let grit = (fine - 0.5) * 0.055 + grain * 0.026;
        dirt = shade(dirt, grit);
        let cell = (p / 15.0).floor();
        let stone = hash(cell.x as i32, cell.y as i32, 53);
        let edging = smoothstep(43.0, 60.0, lane_d) * (1.0 - smoothstep(70.0, 88.0, lane_d));
        if stone > 0.77 && edging > 0.05 {
            let pebble = if stone > 0.91 {
                rgb(156, 148, 113)
            } else {
                rgb(82, 85, 67)
            };
            dirt = mix(dirt, pebble, edging * (stone - 0.74) * 1.8);
        }
        c = mix(c, dirt, path_mask);
    }

    let river_d = fields.river.sample(p);
    let river_warp = (noise(p.x * 0.025, p.y * 0.025, 61) - 0.5) * 12.0;
    let bank_d = river_d + river_warp;
    let wet = 1.0 - smoothstep(82.0, 108.0, bank_d);
    if wet > 0.0 {
        c = mix(c, rgb(61, 78, 59), wet * 0.68);
        let foam_soil = smoothstep(70.0, 78.0, bank_d) * (1.0 - smoothstep(82.0, 91.0, bank_d));
        c = mix(
            c,
            rgb(129, 137, 101),
            foam_soil * smoothstep(0.38, 0.75, fine) * 0.48,
        );
    }
    let water = 1.0 - smoothstep(72.0, 83.0, bank_d);
    if water > 0.0 {
        let depth = smoothstep(8.0, 76.0, river_d);
        let mut water_col = mix(rgb(22, 65, 79), rgb(38, 105, 111), depth);
        water_col = mix(
            water_col,
            rgb(65, 126, 119),
            smoothstep(53.0, 78.0, river_d) * 0.65,
        );
        let current = noise((p.x + p.y) * 0.018, (p.x - p.y) * 0.065, 67);
        let glimmer = smoothstep(0.67, 0.88, current) * 0.07;
        water_col = shade(water_col, (middle - 0.5) * 0.055 + glimmer);
        c = mix(c, water_col, water);
    }

    let h = fields.height.sample(p);
    let south_h = fields.height.sample(p + vec2(0.0, CLIFF_HEIGHT));
    let face = smoothstep(12.0, 39.0, h - south_h);
    if face > 0.0 {
        let strata = (p.y * 0.21 + noise(p.x * 0.035, p.y * 0.035, 73) * 5.0).sin();
        let fractured = fbm(p.x * 0.045, p.y * 0.022, 79);
        let mut rock = mix(rgb(43, 51, 48), rgb(84, 84, 70), fractured);
        rock = shade(rock, strata * 0.036 - face * 0.045);
        let moss = smoothstep(0.60, 0.82, noise(p.x * 0.055, p.y * 0.055, 83));
        rock = mix(rock, rgb(59, 73, 47), moss * 0.18);
        c = mix(c, rock, face);
        let lip = smoothstep(0.02, 0.12, face) * (1.0 - smoothstep(0.35, 0.75, face));
        c = mix(c, rgb(131, 127, 96), lip * 0.68);
    } else {
        c = shade(c, h * 0.00065);
    }
    let border_west = smoothstep(24.0, 43.0, p.x) * (1.0 - smoothstep(112.0, 138.0, p.x));
    let border_east =
        smoothstep(24.0, 43.0, SIZE - p.x) * (1.0 - smoothstep(112.0, 138.0, SIZE - p.x));
    let border_south = smoothstep(SIZE - 140.0, SIZE - 116.0, p.y);
    let border_face = border_west.max(border_east).max(border_south);
    if border_face > 0.0 {
        let fractured = fbm(p.x * 0.038, p.y * 0.026, 557);
        let layers = (p.x * 0.075 + p.y * 0.11 + noise(p.x * 0.025, p.y * 0.025, 559) * 4.0).sin();
        let mut rock = mix(rgb(51, 60, 54), rgb(96, 97, 79), fractured);
        rock = shade(rock, layers * 0.026 + (fine - 0.5) * 0.025);
        let moss = smoothstep(0.62, 0.84, noise(p.x * 0.045, p.y * 0.045, 563));
        rock = mix(rock, rgb(62, 79, 49), moss * 0.20);
        c = mix(c, rock, border_face * 0.96);
    }
    let side_contact = smoothstep(108.0, 126.0, p.x) * (1.0 - smoothstep(126.0, 166.0, p.x));
    c = shade(c, -side_contact * 0.045);
    let contact = (fields.height.sample(p - vec2(0.0, 24.0)) - h).max(0.0);
    c = shade(c, -contact * 0.0013);
    shade(
        c,
        (middle - 0.5) * 0.072 + (fine - 0.5) * 0.025 + grain * 0.014,
    )
}

thread_local! {
    static GROUND: RefCell<Option<Ground>> = const { RefCell::new(None) };
    static REGISTRY: RefCell<Option<PropRegistry>> = const { RefCell::new(None) };
}
fn ensure_props() {
    REGISTRY.with(|registry| {
        if registry.borrow().is_none() {
            *registry.borrow_mut() = Some(PropRegistry::new());
        }
    });
}
pub fn ensure_ground() {
    ensure_props();
    GROUND.with(|ground| {
        if ground.borrow().is_some() {
            return;
        }
        let props = REGISTRY.with(|registry| {
            let registry = registry.borrow();
            let registry = registry.as_ref().unwrap();
            registry
                .buckets
                .iter()
                .flatten()
                .copied()
                .collect::<Vec<_>>()
        });
        *ground.borrow_mut() = Some(Ground::new(&props));
    });
}

#[derive(Clone, Copy)]
enum TreeKind {
    Oak,
    Pine,
    Alder,
}
#[derive(Clone, Copy)]
enum PropKind {
    Tree(TreeKind),
    Rock,
    Shrub,
    Landmark(usize, usize),
}
/// No grove prop stands closer than this to a tower: a tower's plinth (body 72)
/// plus a hero and a tree's reach still leave a lane-wide way round it.
const TOWER_CLEARING: f32 = 200.0;
/// No tree, rock or shrub stands closer than this to a side or hidden shop
/// (`sim::SHOP_SITES`): its stall (about 130 by 90 units) and the ground round it.
const SHOP_CLEARING: f32 = 180.0;
/// `p` is inside a shop's clearing.
fn near_shop(p: Vec2) -> bool {
    crate::sim::SHOP_SITES.iter().any(|&(_, at)| at.distance(p) < SHOP_CLEARING)
}
#[derive(Clone, Copy)]
pub struct Prop {
    pub y: f32,
    pos: Vec2,
    scale: f32,
    seed: u32,
    kind: PropKind,
}
// Only the client's registry gets the extra groves. PropRegistry::new is also
// used to *generate* forest_fill, so inserting them there would recurse.
pub fn fill_forest(trees: impl Iterator<Item = (Vec2, f32, u32, u8)>) {
    ensure_props();
    REGISTRY.with(|r| {
        let mut registry = r.borrow_mut();
        let registry = registry.as_mut().unwrap();
        for (pos, scale, seed, variant) in trees {
            let kind = match variant {
                1 => TreeKind::Pine,
                2 => TreeKind::Alder,
                _ => TreeKind::Oak,
            };
            registry.insert(Prop { pos, y: pos.y, scale, seed, kind: PropKind::Tree(kind) });
        }
    });
}

impl Prop {
    /// Forge atlas, anchor, variant, size. Keep this file usable by layout.rs
    /// without linking the client's texture cache into the simulation.
    pub fn sprite(&self) -> Option<(&'static str, Vec2, usize, f32)> {
        let s = self.seed;
        let p = self.pos;
        let (name, size) = match self.kind {
            PropKind::Tree(kind) => {
                let dusk = p.x - p.y > (s % 801) as f32 - 400.;
                let name = match (dusk, kind) {
                    (true, TreeKind::Pine) => "tree_pine",
                    (true, _) => "tree_dusk",
                    (_, TreeKind::Alder) => "tree_birch",
                    _ if s % 7 == 0 => "tree_autumn",
                    _ => "tree_oak",
                };
                (name, self.scale / 101.)
            }
            PropKind::Shrub => ("bush", self.scale / 25.),
            PropKind::Rock => (["rock_a", "rock_b", "stump"][s as usize % 3], self.scale / 27.),
            PropKind::Landmark(..) => return None,
        };
        Some((name, p, s as usize, size))
    }
}

struct PropRegistry {
    buckets: Vec<Vec<Prop>>,
}
impl PropRegistry {
    fn new() -> Self {
        let mut registry = Self {
            buckets: vec![Vec::new(); BUCKETS * BUCKETS],
        };
        let spacing = 112.0;
        let count = (SIZE / spacing) as i32 + 1;
        for iy in 0..count {
            for ix in 0..count {
                let n = hash(ix, iy, 401);
                let p = vec2(
                    ix as f32 * spacing - 8.0 + n * (spacing + 16.0),
                    iy as f32 * spacing - 8.0 + hash(ix, iy, 403) * (spacing + 16.0),
                );
                if p.x < 112.0 || p.y < 112.0 || p.x > SIZE - 112.0 || p.y > SIZE - 112.0 {
                    continue;
                }
                if lane_distance(p) < 118.0
                    || path_distance(p, &RIVER) < 116.0
                    || trail_distance(p) < 54.0
                    || camp_distance(p) < 54.0
                    || BASES.iter().any(|base| base.distance(p) < 292.0)
                    // every tower stands in a clearing wide enough to walk round its plinth
                    || (0..12).any(|k| {
                        crate::sim::tower_pos(k / 6, k / 2 % 3, k % 2).distance(p) < TOWER_CLEARING
                    })
                    || (0..LANES.len()).any(|lane| {
                        [1, 3]
                            .iter()
                            .any(|&node| landmark_position(lane, node).distance(p) < 126.0)
                    })
                {
                    continue;
                }
                let grove = fbm(p.x * 0.003, p.y * 0.003, 409);
                let seed = (ix as u32 * 73856) ^ (iy as u32 * 19349);
                if n < 0.105 {
                    let kind = if n < 0.038 {
                        PropKind::Rock
                    } else {
                        PropKind::Shrub
                    };
                    registry.insert(Prop {
                        y: p.y,
                        pos: p,
                        scale: 13.0 + hash(ix, iy, 411) * 17.0,
                        seed,
                        kind,
                    });
                    continue;
                }
                if n + grove * 0.20 < 0.20 {
                    continue;
                }
                if elevation(p) - elevation(p + vec2(0.0, CLIFF_HEIGHT)) > 14.0 {
                    continue;
                }
                let species = hash(ix, iy, 417);
                let kind = if species < 0.30 {
                    TreeKind::Pine
                } else if species < 0.56 || grove > 0.67 {
                    TreeKind::Alder
                } else {
                    TreeKind::Oak
                };
                registry.insert(Prop {
                    y: p.y,
                    pos: p,
                    scale: 52.0 + hash(ix, iy, 421) * 31.0,
                    seed,
                    kind: PropKind::Tree(kind),
                });
                if n > 0.80 {
                    let q = p + vec2(
                        (hash(ix, iy, 429) - 0.5) * 82.0,
                        28.0 + hash(ix, iy, 431) * 42.0,
                    );
                    if q.x > 112.0
                        && q.y > 112.0
                        && q.x < SIZE - 112.0
                        && q.y < SIZE - 112.0
                        && lane_distance(q) > 122.0
                        && path_distance(q, &RIVER) > 116.0
                        && trail_distance(q) > 54.0
                        && camp_distance(q) > 54.0
                        && elevation(q) - elevation(q + vec2(0.0, CLIFF_HEIGHT)) < 14.0
                        && BASES.iter().all(|base| base.distance(q) > 292.0)
                        && (0..LANES.len()).all(|lane| {
                            [1, 3]
                                .iter()
                                .all(|&node| landmark_position(lane, node).distance(q) > 120.0)
                        })
                    {
                        registry.insert(Prop {
                            y: q.y,
                            pos: q,
                            scale: 43.0 + hash(ix, iy, 433) * 22.0,
                            seed: seed ^ 0x9e37,
                            kind: PropKind::Tree(kind),
                        });
                    }
                }
                if n > 0.74 {
                    let q = p + vec2(
                        (hash(ix, iy, 423) - 0.5) * 74.0,
                        30.0 + hash(ix, iy, 425) * 30.0,
                    );
                    if lane_distance(q) > 105.0
                        && path_distance(q, &RIVER) > 104.0
                        && camp_distance(q) > 30.0
                    {
                        registry.insert(Prop {
                            y: q.y,
                            pos: q,
                            scale: 15.0 + hash(ix, iy, 427) * 12.0,
                            seed: seed ^ 0x45af,
                            kind: PropKind::Shrub,
                        });
                    }
                }
            }
        }
        // the side and hidden shops' stalls stand in clearings of their own
        for bucket in &mut registry.buckets {
            bucket.retain(|prop| !near_shop(prop.pos));
        }
        for lane in 0..LANES.len() {
            for node in [1, 3] {
                let p = landmark_position(lane, node);
                registry.insert(Prop {
                    y: p.y,
                    pos: p,
                    scale: 1.0,
                    seed: (lane * 17 + node) as u32,
                    kind: PropKind::Landmark(lane, node),
                });
            }
        }
        registry
    }
    fn insert(&mut self, prop: Prop) {
        let x = (prop.pos.x / BUCKET_WORLD).clamp(0.0, BUCKETS as f32 - 1.0) as usize;
        let y = (prop.pos.y / BUCKET_WORLD).clamp(0.0, BUCKETS as f32 - 1.0) as usize;
        self.buckets[y * BUCKETS + x].push(prop);
    }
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
    anchor + side * sign * (136.0 + lane as f32 * 7.0)
}

pub fn props_in_view(view: Rect) -> Vec<Prop> {
    ensure_props();
    let expanded = Rect::new(
        view.x - 150.0,
        view.y - 75.0,
        view.w + 300.0,
        view.h + 380.0,
    );
    let min_x = (expanded.x / BUCKET_WORLD)
        .floor()
        .clamp(0.0, BUCKETS as f32 - 1.0) as usize;
    let max_x = ((expanded.x + expanded.w) / BUCKET_WORLD)
        .floor()
        .clamp(0.0, BUCKETS as f32 - 1.0) as usize;
    let min_y = (expanded.y / BUCKET_WORLD)
        .floor()
        .clamp(0.0, BUCKETS as f32 - 1.0) as usize;
    let max_y = ((expanded.y + expanded.h) / BUCKET_WORLD)
        .floor()
        .clamp(0.0, BUCKETS as f32 - 1.0) as usize;
    let mut result = Vec::new();
    REGISTRY.with(|registry| {
        let registry = registry.borrow();
        let registry = registry.as_ref().unwrap();
        for by in min_y..=max_y {
            for bx in min_x..=max_x {
                for prop in &registry.buckets[by * BUCKETS + bx] {
                    if expanded.contains(prop.pos) {
                        result.push(*prop);
                    }
                }
            }
        }
    });
    result.sort_unstable_by(|a, b| a.y.total_cmp(&b.y));
    result
}

fn quad(center: Vec2, along: Vec2, length: f32, width: f32, color: Color) {
    let a = along * (length * 0.5);
    let b = vec2(-along.y, along.x) * (width * 0.5);
    draw_triangle(center - a - b, center + a - b, center + a + b, color);
    draw_triangle(center - a - b, center + a + b, center - a + b, color);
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
fn organic_blob(p: Vec2, rx: f32, ry: f32, seed: u32, color: Color) {
    const POINTS: usize = 13;
    let mut ring = [Vec2::ZERO; POINTS];
    for (i, point) in ring.iter_mut().enumerate() {
        let angle = i as f32 * std::f32::consts::TAU / POINTS as f32;
        let r = 0.82 + hash(seed as i32, i as i32, 439) * 0.27;
        *point = p + vec2(angle.cos() * rx * r, angle.sin() * ry * r);
    }
    for i in 0..POINTS {
        draw_triangle(p, ring[i], ring[(i + 1) % POINTS], color);
    }
}
const SPRITE_W: u16 = 192;
const SPRITE_H: u16 = 256;
const SPRITE_SCALE: f32 = 96.0;
const SPRITE_BASE_Y: f32 = 240.0;
struct TreeSprites {
    textures: Vec<Texture2D>,
}
thread_local! {
    static TREE_SPRITES: RefCell<Option<TreeSprites>> = const { RefCell::new(None) };
}
fn transparent() -> Color {
    Color::new(0.0, 0.0, 0.0, 0.0)
}
fn bark_pixel(kind: TreeKind, x: f32, y: f32, variant: u32) -> Color {
    let top = match kind {
        TreeKind::Oak => 1.40,
        TreeKind::Pine => 1.60,
        TreeKind::Alder => 1.55,
    };
    let trunk_x = -0.055 * y + (y * 2.7).sin() * 0.012;
    let width = 0.052 + 0.035 * (1.0 - y / top).clamp(0.0, 1.0);
    let mut distance = (x - trunk_x).abs() - width;
    if y < -0.05 || y > top {
        distance = 1.0;
    }
    let branch_a = segment_distance(vec2(x, y), vec2(-0.03, 0.62), vec2(-0.43, 1.29)) - 0.035;
    let branch_b = segment_distance(vec2(x, y), vec2(-0.04, 0.80), vec2(0.39, 1.43)) - 0.030;
    distance = distance.min(branch_a).min(branch_b);
    let alpha = 1.0 - smoothstep(-0.008, 0.015, distance);
    if alpha <= 0.0 {
        return transparent();
    }
    let grain = noise(x * 48.0 + variant as f32 * 3.0, y * 15.0, 601);
    let light = ((trunk_x - x) / width * 0.5 + 0.5).clamp(0.0, 1.0);
    let mut color = mix(
        rgb(53, 42, 31),
        rgb(125, 96, 57),
        light * 0.72 + grain * 0.18,
    );
    if matches!(kind, TreeKind::Alder) {
        color = mix(color, rgb(153, 143, 105), 0.28);
        if grain > 0.72 {
            color = shade(color, -0.10);
        }
    }
    color.a = alpha;
    color
}
const OAK_BLOBS: [(f32, f32, f32, f32); 7] = [
    (-0.38, 1.23, 0.52, 0.48),
    (0.30, 1.26, 0.54, 0.50),
    (-0.20, 1.65, 0.55, 0.50),
    (0.25, 1.68, 0.48, 0.46),
    (-0.02, 1.98, 0.38, 0.34),
    (0.00, 0.98, 0.48, 0.38),
    (-0.02, 1.43, 0.62, 0.55),
];
const ALDER_BLOBS: [(f32, f32, f32, f32); 6] = [
    (-0.26, 0.98, 0.40, 0.48),
    (0.22, 1.14, 0.39, 0.50),
    (-0.22, 1.43, 0.42, 0.53),
    (0.20, 1.63, 0.38, 0.48),
    (-0.10, 1.89, 0.37, 0.43),
    (-0.04, 2.08, 0.27, 0.28),
];
fn broad_canopy(kind: TreeKind, variant: u32, x: f32, y: f32) -> Color {
    let blobs = if matches!(kind, TreeKind::Oak) {
        &OAK_BLOBS[..]
    } else {
        &ALDER_BLOBS[..]
    };
    let warp = (noise(x * 7.0 + variant as f32 * 5.0, y * 7.0, 607) - 0.5) * 0.12
        + (noise(x * 21.0, y * 21.0, 609) - 0.5) * 0.035;
    let mut nearest = 10.0f32;
    let mut local = Vec2::ZERO;
    for (cx, cy, rx, ry) in blobs {
        let q = vec2((x - cx) / rx, (y - cy) / ry);
        let d = q.length() + warp;
        if d < nearest {
            nearest = d;
            local = q;
        }
    }
    let alpha = 1.0 - smoothstep(0.94, 1.045, nearest);
    if alpha <= 0.0 {
        return transparent();
    }
    let coarse = fbm(x * 9.0 + variant as f32 * 11.0, y * 9.0, 613);
    let leaf = noise(x * 48.0, y * 48.0, 617);
    let z = (1.0 - nearest * nearest).max(0.0).sqrt();
    let mut light = 0.42 - local.x * 0.20 + local.y * 0.24 + z * 0.25;
    light += (coarse - 0.5) * 0.34 + (leaf - 0.5) * 0.12;
    let gold = matches!(kind, TreeKind::Alder) && variant == 3;
    let (dark, middle, highlight) = if gold {
        (rgb(49, 62, 35), rgb(105, 111, 50), rgb(158, 150, 76))
    } else if matches!(kind, TreeKind::Alder) {
        (rgb(23, 53, 40), rgb(48, 91, 58), rgb(107, 135, 78))
    } else if variant == 2 {
        (rgb(34, 54, 34), rgb(79, 96, 45), rgb(134, 137, 65))
    } else {
        (rgb(24, 51, 35), rgb(59, 94, 47), rgb(119, 139, 70))
    };
    let mut color = mix(dark, middle, smoothstep(0.05, 0.67, light));
    color = mix(color, highlight, smoothstep(0.57, 1.02, light) * 0.72);
    color = shade(
        color,
        (leaf - 0.5) * 0.052 - smoothstep(0.77, 1.03, nearest) * 0.075,
    );
    color.a = alpha;
    color
}
fn pine_canopy(variant: u32, x: f32, y: f32) -> Color {
    let mut result = transparent();
    for tier in 0..5u32 {
        let base = 0.30 + tier as f32 * 0.25;
        let height = 0.78;
        let t = (y - base) / height;
        if !(0.0..1.0).contains(&t) {
            continue;
        }
        let half = 0.70 - tier as f32 * 0.085;
        let ragged = (noise(x * 22.0 + tier as f32 * 3.0, y * 18.0, 619 + variant) - 0.5) * 0.065;
        let width = half * (1.0 - t) + ragged;
        let edge = width - (x + 0.025 * t).abs();
        let alpha = smoothstep(-0.012, 0.018, edge);
        if alpha <= 0.0 {
            continue;
        }
        let needles = noise(x * 58.0 + tier as f32, y * 38.0, 631 + variant);
        let side = (-x / half).clamp(-1.0, 1.0);
        let light = 0.40 + side * 0.18 + t * 0.12 + (needles - 0.5) * 0.22;
        let mut color = mix(
            rgb(19, 45, 35),
            rgb(49, 86, 51),
            smoothstep(0.08, 0.78, light),
        );
        color = mix(
            color,
            rgb(94, 119, 65),
            smoothstep(0.62, 0.94, light) * 0.58,
        );
        color = shade(
            color,
            -smoothstep(0.0, 0.15, t) * 0.015 + (needles - 0.5) * 0.035,
        );
        color.a = alpha;
        result = color;
    }
    result
}
fn tree_pixel(kind: TreeKind, variant: u32, x: f32, y: f32) -> Color {
    let bark = bark_pixel(kind, x, y, variant);
    let canopy = match kind {
        TreeKind::Pine => pine_canopy(variant, x, y),
        _ => broad_canopy(kind, variant, x, y),
    };
    if canopy.a > 0.0 {
        canopy
    } else {
        bark
    }
}
impl TreeSprites {
    fn new() -> Self {
        let mut textures = Vec::with_capacity(12);
        for kind in [TreeKind::Oak, TreeKind::Pine, TreeKind::Alder] {
            for variant in 0..4u32 {
                let mut image = Image {
                    width: SPRITE_W,
                    height: SPRITE_H,
                    bytes: vec![0; SPRITE_W as usize * SPRITE_H as usize * 4],
                };
                for py in 0..SPRITE_H as usize {
                    for px in 0..SPRITE_W as usize {
                        let x = (px as f32 + 0.5 - SPRITE_W as f32 * 0.5) / SPRITE_SCALE;
                        let y = (SPRITE_BASE_Y - py as f32 - 0.5) / SPRITE_SCALE;
                        let color = tree_pixel(kind, variant, x, y);
                        let i = (py * SPRITE_W as usize + px) * 4;
                        image.bytes[i] = (color.r * 255.0 + 0.5) as u8;
                        image.bytes[i + 1] = (color.g * 255.0 + 0.5) as u8;
                        image.bytes[i + 2] = (color.b * 255.0 + 0.5) as u8;
                        image.bytes[i + 3] = (color.a * 255.0 + 0.5) as u8;
                    }
                }
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                textures.push(texture);
            }
        }
        Self { textures }
    }
}
fn draw_tree(kind: TreeKind, p: Vec2, s: f32, seed: u32, time: f32) {
    TREE_SPRITES.with(|sprites| {
        let mut sprites = sprites.borrow_mut();
        if sprites.is_none() {
            let started = Instant::now();
            *sprites = Some(TreeSprites::new());
            eprintln!(
                "Tree sprites ready: 12 variants, generated in {:.0} ms",
                started.elapsed().as_secs_f64() * 1000.0
            );
        }
        let sprites = sprites.as_ref().unwrap();
        let family = match kind {
            TreeKind::Oak => 0,
            TreeKind::Pine => 4,
            TreeKind::Alder => 8,
        };
        let texture = &sprites.textures[family + seed as usize % 4];
        let sway = (time * 0.48 + seed as f32 * 0.01).sin() * 0.45;
        draw_texture_ex(
            texture,
            p.x - s + sway,
            p.y - 2.5 * s,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(2.0 * s, SPRITE_H as f32 / SPRITE_SCALE * s)),
                ..Default::default()
            },
        );
    });
}
fn oak(p: Vec2, s: f32, seed: u32, time: f32) {
    draw_tree(TreeKind::Oak, p, s, seed, time);
}
fn pine(p: Vec2, s: f32, seed: u32, time: f32) {
    draw_tree(TreeKind::Pine, p, s, seed, time);
}
fn alder(p: Vec2, s: f32, seed: u32, time: f32) {
    draw_tree(TreeKind::Alder, p, s, seed, time);
}
fn shrub(p: Vec2, s: f32, seed: u32) {
    draw_ellipse(
        p.x + 4.0,
        p.y + 3.0,
        s * 0.9,
        s * 0.28,
        0.0,
        rgba(15, 30, 24, 60),
    );
    organic_blob(
        p + vec2(0.0, -s * 0.36),
        s * 0.82,
        s * 0.52,
        seed,
        rgb(36, 72, 45),
    );
    organic_blob(
        p + vec2(-s * 0.22, -s * 0.55),
        s * 0.44,
        s * 0.34,
        seed + 3,
        rgb(68, 99, 52),
    );
    draw_line(
        p.x - s * 0.35,
        p.y - s * 0.65,
        p.x - s * 0.05,
        p.y - s * 0.82,
        1.3,
        rgb(116, 131, 67),
    );
}
fn small_rock(p: Vec2, s: f32, seed: u32) {
    draw_ellipse(
        p.x + s * 0.25,
        p.y + s * 0.18,
        s * 0.95,
        s * 0.34,
        0.1,
        rgba(15, 29, 25, 65),
    );
    let wobble = hash(seed as i32, 0, 467);
    let top = p + vec2(-s * 0.16, -s * (0.64 + wobble * 0.25));
    let left = p + vec2(-s * 0.83, -s * 0.12);
    let right = p + vec2(s * 0.76, -s * 0.06);
    let bottom = p + vec2(s * 0.42, s * 0.22);
    draw_triangle(left, top, right, rgb(105, 111, 94));
    draw_triangle(left, right, bottom, rgb(67, 77, 68));
    draw_triangle(top, right, p + vec2(s * 0.28, -s * 0.34), rgb(83, 92, 80));
    draw_line(
        top.x - s * 0.30,
        top.y + s * 0.12,
        right.x - s * 0.22,
        right.y - s * 0.12,
        1.4,
        rgb(142, 145, 117),
    );
    draw_line(
        top.x,
        top.y + 2.0,
        top.x + s * 0.23,
        top.y + s * 0.40,
        1.2,
        rgb(53, 64, 57),
    );
}

pub fn draw_prop(prop: &Prop, time: f32) {
    match prop.kind {
        PropKind::Tree(TreeKind::Oak) => oak(prop.pos, prop.scale, prop.seed, time),
        PropKind::Tree(TreeKind::Pine) => pine(prop.pos, prop.scale, prop.seed, time),
        PropKind::Tree(TreeKind::Alder) => alder(prop.pos, prop.scale, prop.seed, time),
        PropKind::Rock => small_rock(prop.pos, prop.scale, prop.seed),
        PropKind::Shrub => shrub(prop.pos, prop.scale, prop.seed),
        PropKind::Landmark(lane, node) => {
            lane_landmark(prop.pos, lane, if node == 1 { 1.0 } else { -1.0 }, time)
        }
    }
}

fn mushroom(p: Vec2, size: f32, seed: u32) {
    let glow = if hash(seed as i32, 0, 471) > 0.5 {
        rgb(94, 183, 151)
    } else {
        rgb(145, 119, 184)
    };
    draw_line(
        p.x,
        p.y,
        p.x + size * 0.1,
        p.y - size * 0.75,
        size * 0.18,
        rgb(167, 177, 145),
    );
    draw_ellipse(p.x, p.y - size * 0.83, size * 0.48, size * 0.24, 0.0, glow);
    draw_circle(
        p.x - size * 0.17,
        p.y - size * 0.91,
        size * 0.065,
        rgb(211, 229, 193),
    );
}
fn lane_landmark(p: Vec2, lane: usize, mirror: f32, time: f32) {
    let accent = match lane {
        0 => rgb(170, 133, 204),
        1 => rgb(211, 177, 93),
        _ => rgb(100, 183, 145),
    };
    draw_ellipse(
        p.x + 12.0,
        p.y + 13.0,
        77.0,
        25.0,
        0.0,
        rgba(12, 25, 23, 90),
    );
    draw_ellipse(p.x, p.y + 4.0, 70.0, 24.0, 0.0, rgb(56, 69, 59));
    draw_ellipse(p.x, p.y, 61.0, 20.0, 0.0, rgb(123, 123, 98));
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        diamond(
            p + vec2(a.cos() * 58.0, a.sin() * 17.0),
            5.0,
            3.0,
            rgb(155, 146, 111),
        );
    }
    match lane {
        0 => {
            for side in [-1.0, 1.0] {
                let q = p + vec2(side * 34.0, -8.0);
                draw_rectangle(q.x - 11.0, q.y - 67.0, 22.0, 68.0, rgb(72, 76, 70));
                draw_rectangle(q.x - 9.0, q.y - 66.0, 8.0, 63.0, rgb(137, 132, 110));
                for y in [-18.0, -39.0, -60.0] {
                    draw_line(
                        q.x - 9.0,
                        q.y + y,
                        q.x + 10.0,
                        q.y + y + 1.0,
                        1.5,
                        rgb(53, 62, 57),
                    );
                }
                draw_rectangle(q.x - 15.0, q.y - 75.0, 30.0, 10.0, rgb(159, 148, 117));
                for y in [-24.0, -45.0, -60.0] {
                    diamond(q + vec2(-1.0, y), 2.5, 5.0, accent);
                }
                small_rock(p + vec2(side * 54.0, 4.0), 12.0, 701 + side as u32);
            }
            draw_rectangle(p.x - 38.0, p.y - 86.0, 76.0, 14.0, rgb(99, 100, 90));
            draw_triangle(
                p + vec2(-40.0, -86.0),
                p + vec2(-19.0, -105.0),
                p + vec2(-5.0, -86.0),
                rgb(151, 142, 116),
            );
            draw_triangle(
                p + vec2(40.0, -86.0),
                p + vec2(20.0, -101.0),
                p + vec2(5.0, -86.0),
                rgb(79, 84, 78),
            );
            let gem = p + vec2(0.0, -53.0 + (time * 1.7).sin() * 3.0);
            diamond(gem + vec2(3.0, 4.0), 13.0, 22.0, rgb(56, 50, 68));
            diamond(gem, 10.0, 19.0, accent);
            diamond(gem + vec2(-3.0, -6.0), 2.5, 6.0, rgb(227, 210, 239));
        }
        1 => {
            draw_circle(p.x, p.y - 3.0, 44.0, rgb(68, 78, 65));
            draw_circle_lines(p.x, p.y - 3.0, 38.0, 4.0, rgb(175, 151, 91));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let q = p + vec2(a.cos() * 47.0, a.sin() * 17.0 - 3.0);
                diamond(q, 5.0, 10.0, rgb(157, 145, 105));
                draw_circle(q.x, q.y - 5.0, 1.8, accent);
            }
            for side in [-1.0, 1.0] {
                let q = p + vec2(side * 27.0, -16.0);
                draw_line(
                    q.x,
                    q.y,
                    q.x + side * 8.0,
                    q.y - 58.0,
                    8.0,
                    rgb(102, 94, 70),
                );
                draw_triangle(
                    q + vec2(side * 8.0, -55.0),
                    q + vec2(side * 27.0, -78.0),
                    q + vec2(side * 12.0, -39.0),
                    rgb(197, 169, 96),
                );
            }
            let orb = p + vec2(0.0, -57.0 + (time * 2.0).sin() * 2.5);
            draw_circle(orb.x + 3.0, orb.y + 4.0, 18.0, rgb(124, 91, 47));
            draw_circle(orb.x, orb.y, 17.0, rgb(199, 151, 64));
            draw_circle(orb.x - 4.0, orb.y - 5.0, 10.0, accent);
            draw_circle(orb.x - 8.0, orb.y - 10.0, 3.0, rgb(240, 227, 172));
            for i in 0..3 {
                let a = time * 0.6 + i as f32 * std::f32::consts::TAU / 3.0;
                diamond(orb + vec2(a.cos() * 29.0, a.sin() * 11.0), 2.5, 5.0, accent);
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
                    7.0,
                    rgb(77, 86, 72),
                );
                diamond(q + vec2(mirror * 5.0, -28.0), 4.0, 8.0, accent);
            }
            let spine = p + vec2(0.0, -18.0);
            draw_line(
                spine.x - 35.0,
                spine.y,
                spine.x + 34.0,
                spine.y - 39.0,
                7.0,
                rgb(174, 182, 146),
            );
            for i in 0..4 {
                let q = spine + vec2(-21.0 + i as f32 * 15.0, -10.0 - i as f32 * 6.0);
                draw_line(q.x, q.y, q.x - 14.0, q.y - 24.0, 4.0, rgb(203, 204, 162));
                draw_line(q.x, q.y, q.x + 13.0, q.y + 11.0, 3.0, rgb(145, 157, 128));
            }
            let skull = p + vec2(mirror * 35.0, -62.0);
            diamond(skull, 19.0, 16.0, rgb(192, 196, 155));
            draw_circle(skull.x - 7.0, skull.y - 2.0, 3.5, rgb(43, 65, 53));
            draw_circle(skull.x + 7.0, skull.y - 2.0, 3.5, rgb(43, 65, 53));
            draw_triangle(
                skull + vec2(-14.0, -10.0),
                skull + vec2(-30.0, -32.0),
                skull + vec2(-7.0, -15.0),
                rgb(213, 207, 161),
            );
            draw_triangle(
                skull + vec2(14.0, -10.0),
                skull + vec2(30.0, -32.0),
                skull + vec2(7.0, -15.0),
                rgb(162, 174, 137),
            );
            mushroom(p + vec2(-45.0, 2.0), 22.0, 811);
            mushroom(p + vec2(46.0, 7.0), 16.0, 812);
        }
    }
}

fn visible(view: Rect, p: Vec2, margin: f32) -> bool {
    p.x >= view.x - margin
        && p.y >= view.y - margin
        && p.x <= view.x + view.w + margin
        && p.y <= view.y + view.h + margin
}
fn cliff_lips(view: Rect) {
    for (index, plateau) in PLATEAUS.iter().enumerate() {
        if !visible(view, plateau.center, plateau.radii.max_element() + 80.0) {
            continue;
        }
        let segments = 22;
        for i in 0..segments {
            if (i + index) % 4 != 0 {
                continue;
            }
            let a0 = 0.08 + i as f32 * (std::f32::consts::PI - 0.16) / segments as f32;
            let a1 = 0.08 + (i + 1) as f32 * (std::f32::consts::PI - 0.16) / segments as f32;
            let top0 = plateau.center
                + vec2(a0.cos() * plateau.radii.x, a0.sin() * plateau.radii.y)
                - vec2(0.0, 35.0);
            let top1 = plateau.center
                + vec2(a1.cos() * plateau.radii.x, a1.sin() * plateau.radii.y)
                - vec2(0.0, 35.0);
            let lip0 = top0.lerp(top1, 0.12);
            let lip1 = top0.lerp(top1, 0.64);
            draw_line(lip0.x, lip0.y, lip1.x, lip1.y, 1.5, rgba(139, 137, 104, 95));
            let q = top0.lerp(top1, 0.5);
            draw_line(
                q.x,
                q.y + 7.0,
                q.x + 4.0,
                q.y + 26.0,
                1.4,
                rgba(31, 41, 38, 120),
            );
            draw_line(
                q.x + 5.0,
                q.y + 16.0,
                q.x + 17.0,
                q.y + 17.0,
                1.1,
                rgba(126, 124, 98, 75),
            );
        }
    }
}
fn border_cliffs(view: Rect) {
    let count = 64;
    for i in 0..count {
        let t = (i as f32 + 0.5) * SIZE / count as f32;
        let n = hash(i, 0, 479);
        let half = SIZE / count as f32 * 0.48;
        let north = vec2(t, 52.0 + n * 13.0);
        if visible(view, north, 70.0) {
            draw_line(
                north.x - half,
                north.y,
                north.x + half,
                north.y + (n - 0.5) * 4.0,
                3.0,
                rgb(67, 88, 53),
            );
            draw_line(
                north.x - half,
                north.y - 2.0,
                north.x + half,
                north.y - 2.0,
                1.2,
                rgba(140, 144, 101, 130),
            );
            if i % 3 == 0 {
                draw_line(
                    north.x + 8.0,
                    north.y + 18.0,
                    north.x + 3.0,
                    north.y + 39.0,
                    1.3,
                    rgba(37, 49, 43, 140),
                );
                draw_line(
                    north.x - half * 0.6,
                    north.y + 27.0,
                    north.x + half * 0.4,
                    north.y + 29.0,
                    1.1,
                    rgba(131, 130, 103, 90),
                );
            }
        }
        for (p, flip) in [(vec2(66.0, t), 1.0), (vec2(SIZE - 66.0, t), -1.0)] {
            if !visible(view, p, 70.0) {
                continue;
            }
            draw_line(
                p.x - flip * 18.0,
                p.y - half,
                p.x - flip * 18.0,
                p.y + half,
                2.0,
                rgba(112, 127, 82, 150),
            );
            if i % 3 == 0 {
                draw_line(
                    p.x,
                    p.y - 18.0,
                    p.x + flip * 12.0,
                    p.y + 12.0,
                    1.3,
                    rgba(38, 50, 43, 140),
                );
                draw_line(
                    p.x - flip * 11.0,
                    p.y + 20.0,
                    p.x + flip * 9.0,
                    p.y + 25.0,
                    1.1,
                    rgba(135, 133, 103, 85),
                );
            }
        }
        let south = vec2(t, SIZE - 118.0 + n * 13.0);
        if visible(view, south, 70.0) {
            draw_line(
                south.x - half,
                south.y,
                south.x + half,
                south.y + (n - 0.5) * 4.0,
                3.5,
                rgb(68, 87, 52),
            );
            draw_line(
                south.x - half,
                south.y - 2.0,
                south.x + half,
                south.y - 2.0,
                1.3,
                rgba(140, 140, 99, 135),
            );
            if i % 3 == 0 {
                draw_line(
                    south.x - 5.0,
                    south.y + 12.0,
                    south.x + 2.0,
                    south.y + 39.0,
                    1.4,
                    rgba(38, 49, 42, 145),
                );
                draw_line(
                    south.x - half * 0.7,
                    south.y + 28.0,
                    south.x + half * 0.6,
                    south.y + 30.0,
                    1.1,
                    rgba(135, 132, 101, 90),
                );
            }
        }
    }
}
fn team_accent(team: usize) -> Color {
    if team == 0 {
        rgb(52, 177, 165)
    } else {
        rgb(198, 75, 79)
    }
}
fn ring_stone(p: Vec2, inner: f32, outer: f32, a0: f32, a1: f32, color: Color) {
    let i0 = p + vec2(a0.cos() * inner, a0.sin() * inner);
    let i1 = p + vec2(a1.cos() * inner, a1.sin() * inner);
    let o0 = p + vec2(a0.cos() * outer, a0.sin() * outer);
    let o1 = p + vec2(a1.cos() * outer, a1.sin() * outer);
    draw_triangle(i0, o0, o1, color);
    draw_triangle(i0, o1, i1, color);
}
fn fountain(pool: Vec2, team: usize, time: f32) {
    let accent = team_accent(team);
    draw_circle(pool.x + 6.0, pool.y + 9.0, 89.0, rgba(13, 26, 25, 100));
    draw_circle(pool.x, pool.y + 5.0, 86.0, rgb(60, 71, 65));
    draw_circle(pool.x, pool.y - 4.0, 83.0, rgb(135, 132, 107));
    draw_circle(pool.x, pool.y - 5.0, 69.0, rgb(53, 83, 80));
    draw_circle(
        pool.x,
        pool.y - 6.0,
        59.0,
        mix(rgb(32, 78, 84), accent, 0.20),
    );
    for i in 0..16 {
        let a0 = i as f32 * std::f32::consts::TAU / 16.0 + 0.018;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / 16.0 - 0.018;
        ring_stone(
            pool - vec2(0.0, 5.0),
            70.0,
            82.0,
            a0,
            a1,
            if i % 2 == 0 {
                rgb(156, 149, 117)
            } else {
                rgb(118, 121, 102)
            },
        );
    }
    for i in 0..3 {
        let r = 17.0 + i as f32 * 13.0 + (time * 8.0) % 10.0;
        draw_circle_lines(
            pool.x,
            pool.y - 6.0,
            r,
            1.2,
            rgba(127, 192, 178, 65 - i * 12),
        );
    }
    draw_circle(
        pool.x,
        pool.y - 6.0,
        8.0,
        rgba(accent.r as u8, accent.g as u8, accent.b as u8, 100),
    );
}
fn base_ground(p: Vec2, team: usize, time: f32) {
    let accent = team_accent(team);
    let pool = fountain_at(team);
    let d = (pool - p).normalize();
    // a paved walk from the core back to the fountain
    let walk = pool.distance(p) + 55.0;
    quad(
        (p + pool) * 0.5 + vec2(7.0, 12.0),
        d,
        walk,
        132.0,
        rgba(16, 30, 27, 90),
    );
    quad((p + pool) * 0.5, d, walk, 124.0, rgb(102, 108, 92));
    for i in -3..=3 {
        quad(
            (p + pool) * 0.5 + d * (i as f32 * 25.0),
            d,
            22.0,
            116.0,
            if i % 2 == 0 {
                rgb(132, 130, 103)
            } else {
                rgb(118, 121, 99)
            },
        );
    }
    fountain(pool, team, time);

    let top = p - vec2(0.0, 13.0);
    draw_circle(p.x + 11.0, p.y + 17.0, 192.0, rgba(13, 27, 25, 90));
    draw_circle(p.x, p.y + 7.0, 188.0, rgb(55, 66, 60));
    draw_circle(top.x, top.y, 185.0, rgb(119, 119, 98));
    draw_circle(top.x, top.y, 174.0, rgb(83, 94, 83));
    for (ring, (inner, outer, segments)) in
        [(28.0, 76.0, 10), (78.0, 123.0, 16), (125.0, 169.0, 24)]
            .iter()
            .enumerate()
    {
        for i in 0..*segments {
            let a0 = i as f32 * std::f32::consts::TAU / *segments as f32 + 0.012;
            let a1 = (i + 1) as f32 * std::f32::consts::TAU / *segments as f32 - 0.012;
            let n = hash(i as i32, ring as i32, 487 + team as u32);
            let stone = mix(rgb(94, 105, 93), rgb(132, 130, 105), n * 0.65);
            ring_stone(top, *inner, *outer, a0, a1, stone);
            if i % 5 == 0 {
                let a = (a0 + a1) * 0.5;
                let q = top + vec2(a.cos(), a.sin()) * ((inner + outer) * 0.5);
                draw_line(
                    q.x - 4.0,
                    q.y,
                    q.x + 5.0,
                    q.y + 2.0,
                    1.0,
                    rgba(53, 65, 58, 100),
                );
            }
        }
    }
    for i in 0..28 {
        let a0 = i as f32 * std::f32::consts::TAU / 28.0 + 0.012;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / 28.0 - 0.012;
        ring_stone(
            top,
            171.0,
            184.0,
            a0,
            a1,
            if i % 2 == 0 {
                rgb(157, 148, 114)
            } else {
                rgb(112, 116, 96)
            },
        );
    }
    draw_circle_lines(
        top.x,
        top.y,
        126.0,
        2.0,
        rgba(accent.r as u8, accent.g as u8, accent.b as u8, 105),
    );
    draw_circle_lines(top.x, top.y, 78.0, 1.5, rgba(184, 177, 133, 90));
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let q = top + vec2(a.cos() * 149.0, a.sin() * 149.0);
        diamond(q, 5.0, 9.0, rgb(181, 166, 116));
        diamond(q + vec2(-0.5, -1.0), 2.3, 5.0, accent);
    }
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0
            + time * 0.07 * if team == 0 { 1.0 } else { -1.0 };
        let q = top + vec2(a.cos() * 101.0, a.sin() * 101.0);
        diamond(
            q,
            3.0,
            6.0,
            rgba(accent.r as u8, accent.g as u8, accent.b as u8, 125),
        );
    }
}

fn river_overlay(view: Rect, time: f32) {
    for (si, pair) in RIVER.windows(2).enumerate() {
        let a = pair[0];
        let b = pair[1];
        let d = (b - a).normalize();
        let normal = vec2(-d.y, d.x);
        let steps = (a.distance(b) / 48.0).ceil() as usize;
        for i in 0..steps {
            let seed = (si * 131 + i) as i32;
            let phase = hash(seed, 0, 499);
            let t = (i as f32 + 0.25 + phase * 0.5) / steps as f32;
            let center = a.lerp(b, t);
            let offset = (hash(seed, 1, 503) - 0.5) * 112.0;
            let drift = ((time * (7.0 + phase * 5.0) + phase * 31.0) % 30.0) - 15.0;
            let q = center + normal * offset + d * drift;
            if !visible(view, q, 25.0) {
                continue;
            }
            let pulse = 0.5 + 0.5 * (time * 0.9 + phase * 9.0).sin();
            let len = 7.0 + hash(seed, 2, 509) * 18.0;
            let alpha = (22.0 + pulse * 42.0) as u8;
            draw_line(
                q.x - normal.x * len * 0.5,
                q.y - normal.y * len * 0.5,
                q.x + normal.x * len * 0.5,
                q.y + normal.y * len * 0.5,
                1.1,
                rgba(139, 202, 192, alpha),
            );
            if i % 5 == 0 {
                let r = q + d * 4.0 - normal * 3.0;
                draw_line(
                    r.x,
                    r.y,
                    r.x + normal.x * len * 0.45,
                    r.y + normal.y * len * 0.45,
                    0.8,
                    rgba(200, 224, 202, alpha / 2),
                );
            }
        }
    }
}
fn bridge(p: Vec2, stone: bool) {
    let d = vec2(
        std::f32::consts::FRAC_1_SQRT_2,
        -std::f32::consts::FRAC_1_SQRT_2,
    );
    let side = vec2(-d.y, d.x);
    quad(p + vec2(11.0, 15.0), d, 218.0, 125.0, rgba(12, 30, 31, 105));
    for end in [-1.0, 1.0] {
        let q = p + d * (end * 94.0) + vec2(0.0, 8.0);
        quad(q, d, 27.0, 132.0, rgb(62, 70, 63));
        quad(q - vec2(0.0, 7.0), d, 27.0, 127.0, rgb(128, 125, 99));
    }
    quad(p, d, 207.0, 116.0, rgb(66, 73, 65));
    quad(
        p - vec2(0.0, 4.0),
        d,
        201.0,
        108.0,
        if stone {
            rgb(139, 134, 107)
        } else {
            rgb(105, 83, 55)
        },
    );
    for i in -6..=6 {
        let q = p - vec2(0.0, 4.0) + d * (i as f32 * 15.0);
        let n = hash(i, 0, 521 + stone as u32);
        let color = if stone {
            mix(rgb(124, 123, 101), rgb(166, 155, 119), n)
        } else {
            mix(rgb(91, 70, 46), rgb(139, 111, 70), n)
        };
        quad(q, d, 13.7, 99.0, color);
        draw_line(
            q.x - side.x * 47.0 - d.x * 6.0,
            q.y - side.y * 47.0 - d.y * 6.0,
            q.x + side.x * 47.0 - d.x * 6.0,
            q.y + side.y * 47.0 - d.y * 6.0,
            1.0,
            rgba(57, 61, 51, 105),
        );
        if i % 3 == 0 {
            let r = q + side * ((n - 0.5) * 54.0);
            draw_line(
                r.x - d.x * 4.0,
                r.y - d.y * 4.0,
                r.x + d.x * 3.0 + side.x * 3.0,
                r.y + d.y * 3.0 + side.y * 3.0,
                1.0,
                rgba(50, 52, 43, 115),
            );
        }
    }
    for s in [-1.0, 1.0] {
        let q = p - vec2(0.0, 5.0) + side * (54.0 * s);
        draw_line(
            q.x - d.x * 101.0,
            q.y - d.y * 101.0 + 4.0,
            q.x + d.x * 101.0,
            q.y + d.y * 101.0 + 4.0,
            9.0,
            rgb(57, 66, 59),
        );
        draw_line(
            q.x - d.x * 101.0,
            q.y - d.y * 101.0,
            q.x + d.x * 101.0,
            q.y + d.y * 101.0,
            6.0,
            rgb(117, 116, 94),
        );
        draw_line(
            q.x - d.x * 100.0,
            q.y - d.y * 100.0 - 2.0,
            q.x + d.x * 100.0,
            q.y + d.y * 100.0 - 2.0,
            1.8,
            rgb(185, 172, 128),
        );
        for i in -3..=3 {
            let r = q + d * (i as f32 * 31.0);
            draw_circle(r.x, r.y - 1.0, 4.5, rgb(112, 111, 89));
            draw_circle(r.x - 1.0, r.y - 3.0, 2.7, rgb(177, 163, 119));
        }
    }
}
fn lane_edging(view: Rect) {
    for (lane_index, lane) in LANES.iter().enumerate() {
        for (segment_index, pair) in lane.windows(2).enumerate() {
            let a = pair[0];
            let b = pair[1];
            let d = (b - a).normalize();
            let side = vec2(-d.y, d.x);
            let steps = (a.distance(b) / 39.0).ceil() as usize;
            for i in 0..steps {
                let n = hash((lane_index * 1000 + segment_index * 100 + i) as i32, 0, 571);
                let center = a.lerp(b, (i as f32 + 0.5) / steps as f32);
                for sign in [-1.0, 1.0] {
                    let q = center + side * sign * (63.0 + n * 10.0) + d * ((n - 0.5) * 11.0);
                    if !visible(view, q, 12.0)
                        || path_distance(q, &RIVER) < 94.0
                        || BASES.iter().any(|base| base.distance(q) < 185.0)
                        || n < 0.24
                    {
                        continue;
                    }
                    let stone = if n > 0.72 {
                        rgb(139, 135, 105)
                    } else {
                        rgb(94, 102, 80)
                    };
                    diamond(q, 2.0 + n * 2.8, 1.3 + n * 1.5, stone);
                    draw_line(
                        q.x - 1.5,
                        q.y - 1.0,
                        q.x + 1.5 + n * 2.0,
                        q.y - 1.2,
                        0.7,
                        rgba(188, 178, 133, 110),
                    );
                    if n > 0.82 {
                        let grass = q + side * sign * 5.0;
                        draw_line(
                            grass.x,
                            grass.y,
                            grass.x + sign * 2.0,
                            grass.y - 5.0,
                            0.8,
                            rgb(71, 94, 53),
                        );
                        draw_line(
                            grass.x + 2.0,
                            grass.y,
                            grass.x + 4.0,
                            grass.y - 3.5,
                            0.7,
                            rgb(94, 108, 60),
                        );
                    }
                }
            }
        }
    }
}
fn small_details(view: Rect) {
    let spacing = 92.0;
    let min_x = (view.x.max(0.0) / spacing).floor() as i32;
    let max_x = ((view.x + view.w).min(SIZE) / spacing).ceil() as i32;
    let min_y = (view.y.max(0.0) / spacing).floor() as i32;
    let max_y = ((view.y + view.h).min(SIZE) / spacing).ceil() as i32;
    for iy in min_y..=max_y {
        for ix in min_x..=max_x {
            let n = hash(ix, iy, 541);
            let p = vec2(
                ix as f32 * spacing + n * 70.0,
                iy as f32 * spacing + hash(ix, iy, 543) * 72.0,
            );
            if lane_distance(p) < 73.0
                || path_distance(p, &RIVER) < 100.0
                || BASES.iter().any(|b| b.distance(p) < 190.0)
            {
                continue;
            }
            if n < 0.48 {
                continue;
            }
            let base = if n > 0.82 {
                rgb(102, 119, 65)
            } else {
                rgb(52, 83, 49)
            };
            for j in 0..3 {
                let q = p + vec2(j as f32 * 3.0 - 3.0, 0.0);
                let lean = (hash(ix + j, iy, 547) - 0.5) * 7.0;
                draw_line(
                    q.x,
                    q.y,
                    q.x + lean,
                    q.y - 4.0 - hash(ix, iy + j, 549) * 5.0,
                    0.85,
                    base,
                );
            }
            if n > 0.965 {
                let petal = if n > 0.985 {
                    rgb(193, 184, 135)
                } else {
                    rgb(156, 148, 183)
                };
                for j in 0..4 {
                    let a = j as f32 * std::f32::consts::FRAC_PI_2;
                    draw_circle(p.x + a.cos() * 1.8, p.y - 5.0 + a.sin() * 1.5, 1.25, petal);
                }
            }
        }
    }
}

thread_local! {
    static REPORTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PROFILE: std::cell::Cell<(u32, f64)> = const { std::cell::Cell::new((0, 0.0)) };
}
pub fn terrain(time: f32, center: Vec2) {
    let started = Instant::now();
    ensure_ground();
    let should_report = REPORTED.with(|reported| {
        if reported.get() {
            false
        } else {
            reported.set(true);
            true
        }
    });
    if should_report {
        let count = REGISTRY.with(|registry| {
            registry
                .borrow()
                .as_ref()
                .unwrap()
                .buckets
                .iter()
                .map(Vec::len)
                .sum::<usize>()
        });
        eprintln!(
            "Terrain ready: 36 chunks, {count} sorted props, generated in {:.0} ms",
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    let draw_started = Instant::now();
    let view = Rect::new(center.x - 1200.0, center.y - 800.0, 2400.0, 1600.0);
    draw_rectangle(view.x, view.y, view.w, view.h, rgb(24, 40, 35));
    GROUND.with(|ground| ground.borrow().as_ref().unwrap().draw(view));
    cliff_lips(view);
    border_cliffs(view);
    river_overlay(view, time);
    for (team, &base) in BASES.iter().enumerate() {
        if visible(view, base, 320.0) {
            base_ground(base, team, time);
        }
    }
    for (i, p) in [LANES[0][2], LANES[1][2], LANES[2][2]]
        .into_iter()
        .enumerate()
    {
        if visible(view, p, 170.0) {
            bridge(p, i == 1);
        }
    }
    lane_edging(view);
    small_details(view);
    if PROPS_IN_TERRAIN {
        for prop in props_in_view(view) {
            draw_prop(&prop, time);
        }
    }
    if !should_report && std::env::var_os("ECLIPSE_TERRAIN_PROFILE").is_some() {
        let elapsed = draw_started.elapsed().as_secs_f64() * 1000.0;
        PROFILE.with(|profile| {
            let (count, total) = profile.get();
            if count < 20 {
                profile.set((count + 1, total + elapsed));
                if count == 19 {
                    eprintln!(
                        "Terrain warm-frame CPU submission: {:.2} ms average over 20 frames",
                        (total + elapsed) / 20.0
                    );
                }
            }
        });
    }
}
