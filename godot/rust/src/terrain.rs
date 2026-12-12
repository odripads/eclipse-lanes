//! `MapGen`: builds the 3D battlefield from the sim's map constants (lanes, bases, river).
//!
//! World scale: 1 sim unit = `SCALE` metres (0.02), so the 4800-unit map is 96 m across.
//! World X = sim x * SCALE, world Z = sim y * SCALE, +Y up. The terrain extends `EXT`
//! sim units past every map edge so the camera never sees the void.
use eclipse_lanes::contract::{BASES, LANES, SIZE};
use glam::{vec2, Vec2};
use godot::prelude::*;

/// Metres per sim unit.
pub const SCALE: f32 = 0.02;
/// Terrain margin outside the playable square, in sim units.
pub const EXT: f32 = 900.;
/// Water surface height in metres.
pub const WATER: f32 = -0.34;
/// Base plateau height in metres.
const PLATEAU: f32 = 1.75;
/// Plateau edge distance from each base, in sim units.
const PLATEAU_R: f32 = 1250.;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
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

/// Smooth value noise in 0..1.
fn vnoise(p: Vec2, salt: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let (x, y) = (i.x as i32, i.y as i32);
    let u = f * f * (Vec2::splat(3.) - 2. * f);
    let a = hash(x, y, salt);
    let b = hash(x + 1, y, salt);
    let c = hash(x, y + 1, salt);
    let d = hash(x + 1, y + 1, salt);
    a + (b - a) * u.x + (c - a) * u.y + (a - b - c + d) * u.x * u.y
}

/// Fractal noise in roughly -1..1.
fn fbm(p: Vec2, oct: u32, salt: u32) -> f32 {
    let mut s = 0.;
    let mut amp = 0.5;
    let mut q = p;
    let mut norm = 0.;
    for o in 0..oct {
        s += amp * (vnoise(q, salt + o * 17) * 2. - 1.);
        norm += amp;
        q = q * 2.03 + vec2(17.3, 9.1);
        amp *= 0.5;
    }
    s / norm
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-3)).clamp(0., 1.);
    p.distance(a + ab * t)
}

pub fn lane_distance(p: Vec2) -> f32 {
    let mut best = f32::MAX;
    for lane in LANES {
        for w in lane.windows(2) {
            best = best.min(seg_dist(p, w[0], w[1]));
        }
    }
    best
}

const RIVER: [(f32, f32); 11] = [
    (-0.25, -0.25),
    (-0.03, -0.03),
    (0.11, 0.11),
    (0.25, 0.23),
    (0.37, 0.39),
    (0.50, 0.50),
    (0.62, 0.60),
    (0.76, 0.745),
    (0.895, 0.895),
    (1.03, 1.03),
    (1.25, 1.25),
];

pub fn river_distance(p: Vec2) -> f32 {
    let mut best = f32::MAX;
    for w in RIVER.windows(2) {
        let a = vec2(w[0].0, w[0].1) * SIZE;
        let b = vec2(w[1].0, w[1].1) * SIZE;
        best = best.min(seg_dist(p, a, b));
    }
    best
}

/// Where lanes cross the river (shallow fords).
fn fords() -> [Vec2; 3] {
    [LANES[0][2], LANES[1][2], LANES[2][2]]
}

fn edge_distance(p: Vec2) -> f32 {
    p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y)
}

/// Plateau weight (0 low ground .. 1 on a base plateau) and the distance to the base.
fn plateau(p: Vec2, lane_d: f32) -> (f32, f32) {
    let mut best = (0f32, f32::MAX);
    for b in BASES {
        let d = p.distance(b);
        // ramps where lanes leave the base, steep cliffs elsewhere
        let ramp = smoothstep(300., 140., lane_d);
        let width = 110. + 560. * ramp;
        let wobble = fbm(p * 0.004, 3, 71) * 70.;
        let w = smoothstep(PLATEAU_R + width * 0.5, PLATEAU_R - width * 0.5, d + wobble);
        if w > best.0 || d < best.1 {
            best = (best.0.max(w), best.1.min(d));
        }
    }
    best
}

/// Terrain height in metres at sim point `p`, plus the splat weights
/// (lane dirt, river sand, base stone) used to paint it.
fn sample(p: Vec2) -> (f32, [f32; 3]) {
    let lane_d = lane_distance(p);
    let river_d = river_distance(p);
    let (plat, base_d) = plateau(p, lane_d);
    let edge = edge_distance(p);

    // structural shape: plateaus and the rim around the map
    let rim = smoothstep(160., -420., edge + fbm(p * 0.003, 3, 5) * 120.);
    let rim_h = rim * (3.2 + 2.4 * vnoise(p * 0.0021, 9));
    let mut h = plat * PLATEAU + rim_h;

    // rolling ground away from lanes, stronger inside the forests
    let open = smoothstep(120., 420., lane_d).min(smoothstep(160., 520., river_d));
    let bumps = fbm(p * 0.0011, 4, 3) * 0.45 + fbm(p * 0.006, 3, 4) * 0.12;
    let lane_w = smoothstep(240., 95., lane_d);
    h += bumps * (0.25 + 0.75 * open) * (1. - 0.85 * lane_w) * (1. - 0.7 * plat);
    h -= lane_w * 0.05;

    // the river channel with shallow fords where lanes cross
    let ford = fords()
        .iter()
        .map(|f| smoothstep(300., 140., p.distance(*f)))
        .fold(0., f32::max);
    let bed = -0.95 + 0.5 * ford;
    let channel = smoothstep(270., 65., river_d + fbm(p * 0.005, 2, 21) * 25.);
    h = h + (bed - h) * channel;

    // splat weights
    let n = fbm(p * 0.02, 3, 31);
    let dirt = smoothstep(108., 62., lane_d + n * 28.);
    let sand = smoothstep(300., 205., river_d + n * 40.) * (1. - 0.6 * dirt);
    let plaza = smoothstep(560., 470., base_d + n * 30.);
    (h, [dirt, sand, plaza])
}

/// The generated battlefield. Call `build()` once, then read the arrays.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct MapGen {
    res: usize,
    heights: Vec<f32>,
    normals: Vec<Vector3>,
    splat_res: usize,
    splat: Vec<u8>,
    aux: Vec<u8>,
    trees: Vec<f32>,
    rocks: Vec<f32>,
    grass: Vec<f32>,
    flowers: Vec<f32>,
    base: Base<RefCounted>,
}

impl MapGen {
    fn extent() -> (f32, f32) {
        (-EXT, SIZE + 2. * EXT)
    }
    /// Sim point of grid vertex (i, j).
    fn grid_point(&self, i: usize, j: usize) -> Vec2 {
        let (o, s) = Self::extent();
        let step = s / self.res as f32;
        vec2(o + i as f32 * step, o + j as f32 * step)
    }
    fn h_at(&self, p: Vec2) -> f32 {
        let (o, s) = Self::extent();
        let n = self.res;
        let g = (p - Vec2::splat(o)) / s * n as f32;
        let g = g.clamp(Vec2::ZERO, Vec2::splat(n as f32 - 1e-3));
        let (i, j) = (g.x as usize, g.y as usize);
        let (fx, fy) = (g.x - i as f32, g.y - j as f32);
        let w = n + 1;
        let h00 = self.heights[j * w + i];
        let h10 = self.heights[j * w + i + 1];
        let h01 = self.heights[(j + 1) * w + i];
        let h11 = self.heights[(j + 1) * w + i + 1];
        // match the mesh triangulation (split along the 00-11 diagonal)
        if fx >= fy {
            h00 + (h10 - h00) * fx + (h11 - h10) * fy
        } else {
            h00 + (h11 - h01) * fx + (h01 - h00) * fy
        }
    }
    fn slope_at(&self, p: Vec2) -> f32 {
        let e = 12.;
        let dx = (self.h_at(p + vec2(e, 0.)) - self.h_at(p - vec2(e, 0.))) / (2. * e * SCALE);
        let dy = (self.h_at(p + vec2(0., e)) - self.h_at(p - vec2(0., e))) / (2. * e * SCALE);
        (dx * dx + dy * dy).sqrt()
    }
    fn push_inst(out: &mut Vec<f32>, p: Vec2, y: f32, scale: f32, rot: f32, variant: f32) {
        out.extend_from_slice(&[p.x * SCALE, y, p.y * SCALE, scale, rot, variant]);
    }

    fn build_grid(&mut self) {
        let n = self.res;
        let w = n + 1;
        self.heights = vec![0.; w * w];
        for j in 0..w {
            for i in 0..w {
                self.heights[j * w + i] = sample(self.grid_point(i, j)).0;
            }
        }
        let (_, s) = Self::extent();
        let step = s / n as f32 * SCALE;
        self.normals = vec![Vector3::UP; w * w];
        for j in 0..w {
            for i in 0..w {
                let h = |a: usize, b: usize| self.heights[b * w + a];
                let l = h(i.saturating_sub(1), j);
                let r = h((i + 1).min(n), j);
                let u = h(i, j.saturating_sub(1));
                let d = h(i, (j + 1).min(n));
                let nx = (l - r) / (2. * step);
                let nz = (u - d) / (2. * step);
                self.normals[j * w + i] = Vector3::new(nx, 1., nz).normalized();
            }
        }
    }

    fn build_scatter(&mut self) {
        let structures: Vec<Vec2> = (0..2)
            .flat_map(|t| {
                (0..3).flat_map(move |l| {
                    (0..2).map(move |tier| eclipse_lanes::sim::tower_pos(t, l, tier))
                })
            })
            .chain(BASES)
            .collect();
        let (o, s) = Self::extent();
        // Trees: jittered grid, dense forests between lanes, clearings from noise.
        let step = 62.;
        let cells = (s / step) as i32;
        self.trees.clear();
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 11), hash(gx, gy, 12)) - Vec2::splat(0.5);
                let p = vec2(o, o) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit * 0.9) * step;
                let lane_d = lane_distance(p);
                let river_d = river_distance(p);
                let n = fbm(p * 0.0016, 3, 41);
                let edge_n = fbm(p * 0.01, 2, 43) * 55.;
                if lane_d < 215. + edge_n + n.max(0.) * 140. {
                    continue;
                }
                if river_d < 300. + edge_n {
                    continue;
                }
                if BASES.iter().any(|b| p.distance(*b) < 1080. + edge_n) {
                    continue;
                }
                if structures.iter().any(|t| t.distance(p) < 300.) {
                    continue;
                }
                // clearings inside the forest
                if n < -0.32 && edge_distance(p) > 300. {
                    continue;
                }
                if hash(gx, gy, 13) < 0.08 {
                    continue;
                }
                let y = self.h_at(p);
                if y < WATER + 0.1 || self.slope_at(p) > 1.1 {
                    continue;
                }
                let r = hash(gx, gy, 14);
                // conifers on high ground and the map rim, broadleaf in the vale
                let high = smoothstep(0.6, 2.2, y) + smoothstep(200., -200., edge_distance(p));
                let variant = if r < 0.18 + 0.6 * high + 0.25 * fbm(p * 0.002, 2, 47) {
                    1.
                } else if r > 0.9 {
                    2.
                } else {
                    0.
                };
                let scale = 0.78 + 0.5 * hash(gx, gy, 15) + 0.25 * smoothstep(300., 900., lane_d);
                let rot = hash(gx, gy, 16) * std::f32::consts::TAU;
                Self::push_inst(&mut self.trees, p, y, scale, rot, variant);
            }
        }
        // Rocks: lane shoulders, river banks, cliff faces and the forest floor.
        self.rocks.clear();
        let step = 95.;
        let cells = (s / step) as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 21), hash(gx, gy, 22)) - Vec2::splat(0.5);
                let p = vec2(o, o) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit) * step;
                let lane_d = lane_distance(p);
                let river_d = river_distance(p);
                let slope = self.slope_at(p);
                let r = hash(gx, gy, 23);
                let shoulder = (lane_d > 150. && lane_d < 260.) as i32 as f32 * 0.07;
                let bank = (river_d > 150. && river_d < 300.) as i32 as f32 * 0.14;
                let cliff = smoothstep(0.45, 0.9, slope) * 0.75;
                let forest = (lane_d > 300. && river_d > 320.) as i32 as f32 * 0.035;
                let chance = shoulder + bank + cliff + forest;
                if r > chance || lane_d < 140. || structures.iter().any(|t| t.distance(p) < 160.) {
                    continue;
                }
                if BASES.iter().any(|b| p.distance(*b) < 600.) {
                    continue;
                }
                let y = self.h_at(p);
                let big = cliff > 0.3;
                let scale = if big {
                    1.1 + 1.3 * hash(gx, gy, 24)
                } else {
                    0.35 + 0.6 * hash(gx, gy, 24) * hash(gx, gy, 25)
                };
                let rot = hash(gx, gy, 26) * std::f32::consts::TAU;
                let variant = (hash(gx, gy, 27) * 3.).floor();
                Self::push_inst(&mut self.rocks, p, y - 0.08 * scale, scale, rot, variant);
            }
        }
        // Grass tufts and flowers on open grass inside the playable square.
        self.grass.clear();
        self.flowers.clear();
        let step = 34.;
        let cells = ((SIZE + 600.) / step) as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 31), hash(gx, gy, 32)) - Vec2::splat(0.5);
                let p = vec2(-300., -300.) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit) * step;
                let (_, [dirt, sand, plaza]) = sample(p);
                let open = 1. - dirt.max(sand).max(plaza);
                let dens = 0.5 + 0.5 * fbm(p * 0.004, 3, 33);
                let r = hash(gx, gy, 34);
                if r > open * (0.25 + 0.75 * dens) {
                    continue;
                }
                let y = self.h_at(p);
                if y < WATER + 0.05 {
                    continue;
                }
                let rot = hash(gx, gy, 35) * std::f32::consts::TAU;
                let scale = 0.65 + 0.7 * hash(gx, gy, 36);
                if hash(gx, gy, 37) < 0.075 * (0.4 + dens) && lane_distance(p) > 120. {
                    let variant = (hash(gx, gy, 38) * 4.).floor();
                    Self::push_inst(&mut self.flowers, p, y, scale, rot, variant);
                } else {
                    let variant = (hash(gx, gy, 39) * 2.).floor();
                    Self::push_inst(&mut self.grass, p, y, scale, rot, variant);
                }
            }
        }
    }

    fn build_splat(&mut self) {
        let n = self.splat_res;
        let (o, s) = Self::extent();
        self.splat = vec![0; n * n * 4];
        self.aux = vec![0; n * n * 4];
        // forest shade: rasterise tree canopies (blurred discs)
        let mut shade = vec![0f32; n * n];
        let texel = s / n as f32;
        for t in self.trees.chunks(6) {
            let c = vec2(t[0], t[2]) / SCALE;
            let r = 95. * t[3];
            let rr = (r / texel).ceil() as i32 + 1;
            let ci = ((c.x - o) / texel) as i32;
            let cj = ((c.y - o) / texel) as i32;
            for dj in -rr..=rr {
                for di in -rr..=rr {
                    let (i, j) = (ci + di, cj + dj);
                    if i < 0 || j < 0 || i >= n as i32 || j >= n as i32 {
                        continue;
                    }
                    let d = vec2(di as f32, dj as f32).length() * texel;
                    let v = smoothstep(r, r * 0.35, d) * 0.6;
                    let k = j as usize * n + i as usize;
                    shade[k] = (shade[k] + v).min(1.);
                }
            }
        }
        for j in 0..n {
            for i in 0..n {
                let p = vec2(o + (i as f32 + 0.5) * texel, o + (j as f32 + 0.5) * texel);
                let (_, [dirt, sand, plaza]) = sample(p);
                let slope = self.slope_at(p);
                let rock = smoothstep(0.42, 0.85, slope + fbm(p * 0.02, 2, 51) * 0.12);
                let k = (j * n + i) * 4;
                self.splat[k] = (dirt * 255.) as u8;
                self.splat[k + 1] = (sand * 255.) as u8;
                self.splat[k + 2] = (rock * 255.) as u8;
                self.splat[k + 3] = (plaza * 255.) as u8;
                let meadow = 0.5 + 0.5 * fbm(p * 0.0025, 3, 61);
                let wet = smoothstep(330., 180., river_distance(p));
                self.aux[k] = (shade[j * n + i] * 255.) as u8;
                self.aux[k + 1] = (meadow * 255.) as u8;
                self.aux[k + 2] = (wet * 255.) as u8;
                self.aux[k + 3] = 255;
            }
        }
    }
}

#[godot_api]
impl MapGen {
    /// Generate heights, splat maps and scatter. `res` = terrain cells per side.
    #[func]
    fn build(&mut self, res: i64, splat_res: i64) {
        self.res = res.clamp(32, 1024) as usize;
        self.splat_res = splat_res.clamp(64, 4096) as usize;
        self.build_grid();
        self.build_scatter();
        self.build_splat();
    }

    #[func]
    fn scale() -> f32 {
        SCALE
    }
    #[func]
    fn water_level() -> f32 {
        WATER
    }
    /// Sim-unit origin of the terrain square (negative: it extends past the map).
    #[func]
    fn extent_origin() -> f32 {
        Self::extent().0
    }
    /// Sim-unit side of the terrain square.
    #[func]
    fn extent_size() -> f32 {
        Self::extent().1
    }

    /// Terrain height in metres at sim point (x, y).
    #[func]
    fn height(&self, x: f32, y: f32) -> f32 {
        self.h_at(vec2(x, y))
    }
    /// Steepness (rise over run) at sim point (x, y).
    #[func]
    fn slope(&self, x: f32, y: f32) -> f32 {
        self.slope_at(vec2(x, y))
    }
    #[func]
    fn lane_distance(x: f32, y: f32) -> f32 {
        lane_distance(vec2(x, y))
    }
    #[func]
    fn river_distance(x: f32, y: f32) -> f32 {
        river_distance(vec2(x, y))
    }

    #[func]
    fn vertices(&self) -> PackedVector3Array {
        let w = self.res + 1;
        let mut v = Vec::with_capacity(w * w);
        for j in 0..w {
            for i in 0..w {
                let p = self.grid_point(i, j) * SCALE;
                v.push(Vector3::new(p.x, self.heights[j * w + i], p.y));
            }
        }
        PackedVector3Array::from(v)
    }
    #[func]
    fn normals(&self) -> PackedVector3Array {
        self.normals
            .iter()
            .map(|n| Vector3::new(n.x, n.y, n.z))
            .collect()
    }
    /// 0..1 across the whole terrain square (for the splat maps).
    #[func]
    fn uvs(&self) -> PackedVector2Array {
        let w = self.res + 1;
        let mut v = Vec::with_capacity(w * w);
        for j in 0..w {
            for i in 0..w {
                v.push(Vector2::new(i as f32 / self.res as f32, j as f32 / self.res as f32));
            }
        }
        PackedVector2Array::from(v)
    }
    #[func]
    fn indices(&self) -> PackedInt32Array {
        let n = self.res;
        let w = (n + 1) as i32;
        let mut idx = Vec::with_capacity(n * n * 6);
        for j in 0..n as i32 {
            for i in 0..n as i32 {
                let a = j * w + i;
                let b = a + 1;
                let c = a + w;
                let d = c + 1;
                // clockwise front faces for Godot, split along a-d
                idx.extend_from_slice(&[a, b, d, a, d, c]);
            }
        }
        PackedInt32Array::from(idx)
    }

    /// RGBA8: lane dirt, river sand, cliff rock, base stone.
    #[func]
    fn splat_bytes(&self) -> PackedByteArray {
        PackedByteArray::from(self.splat.as_slice())
    }
    /// RGBA8: forest shade, meadow tint, river wetness, 1.
    #[func]
    fn aux_bytes(&self) -> PackedByteArray {
        PackedByteArray::from(self.aux.as_slice())
    }
    #[func]
    fn splat_size(&self) -> i64 {
        self.splat_res as i64
    }

    /// Instances, 6 floats each: x, y, z (metres), scale, rotation, variant.
    /// `kind` is "trees", "rocks", "grass" or "flowers".
    #[func]
    fn scatter(&self, kind: GString) -> PackedFloat32Array {
        let v = match kind.to_string().as_str() {
            "trees" => &self.trees,
            "rocks" => &self.rocks,
            "grass" => &self.grass,
            "flowers" => &self.flowers,
            _ => return PackedFloat32Array::new(),
        };
        PackedFloat32Array::from(v.as_slice())
    }
}
