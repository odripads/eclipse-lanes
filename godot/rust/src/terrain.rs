//! `MapGen`: builds the 3D battlefield from the sim's lanes and bases and the 2D client's
//! layout (`src/terrain.rs` via `layout2d`), so both clients show the same battlefield.
//!
//! World scale: 1 sim unit = `SCALE` metres (0.02), so the 4800-unit map is 96 m across.
//! World X = sim x * SCALE, world Z = sim y * SCALE, +Y up. The terrain extends `EXT`
//! sim units past every map edge so the camera never sees the void.
use crate::layout2d::{self, Layout};
use eclipse_lanes::contract::{BASES, LANES, SIZE};
use glam::{vec2, Vec2};
use godot::prelude::*;
use std::sync::OnceLock;

/// Metres per sim unit.
pub const SCALE: f32 = 0.02;
/// Terrain margin outside the playable square, in sim units. The camera can see the
/// forested hills well beyond the playable edge, but never the end of this skirt.
pub const EXT: f32 = 3000.;
/// Water surface height in metres.
pub const WATER: f32 = -0.34;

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

/// The 2D client's layout (river, trails, plateaus, bridges, shrines, scenery), built once.
pub fn lay() -> &'static Layout {
    static L: OnceLock<Layout> = OnceLock::new();
    L.get_or_init(layout2d::layout)
}

fn path_dist(p: Vec2, path: &[Vec2]) -> f32 {
    let mut best = f32::MAX;
    for w in path.windows(2) {
        best = best.min(seg_dist(p, w[0], w[1]));
    }
    best
}

pub fn river_distance(p: Vec2) -> f32 {
    path_dist(p, &lay().river)
}

/// Bends of the drawn river: how far (sim units) its deepest line swings to either side of
/// the sim's centre line, and the length of one full bend along it.
const MEANDER: f32 = 44.;
const MEANDER_LEN: f32 = 980.;

/// Distance from `p` to the drawn river's deepest line: the sim's centre line swung into
/// gentle bends that die out at the bridges (their decks span a straight channel).
/// Only the 3D client's ground uses it; the sim's river (open ground everywhere) is the
/// straight `river_distance` corridor, and `height` keeps the water inside it.
fn thalweg_distance(p: Vec2) -> f32 {
    let path = &lay().river;
    let (mut best, mut along, mut side) = (f32::MAX, 0., 0.);
    let mut s0 = 0.;
    for w in path.windows(2) {
        let d = w[1] - w[0];
        let len = d.length().max(1e-3);
        let t = ((p - w[0]).dot(d) / (len * len)).clamp(0., 1.);
        let dist = p.distance(w[0] + d * t);
        if dist < best {
            best = dist;
            along = s0 + t * len;
            side = dist * d.perp_dot(p - w[0]).signum();
        }
        s0 += len;
    }
    let calm = lay()
        .bridges
        .iter()
        .map(|b| smoothstep(220., 560., p.distance(*b)))
        .fold(1., f32::min);
    let swing = MEANDER * (along * std::f32::consts::TAU / MEANDER_LEN + 0.7).sin() * calm;
    (side - swing).abs()
}

/// How deep the channel is cut at `p`, 0 (banks and beyond) to 1 (the flat bed): the sim's
/// straight channel, narrowed on the inside of each bend of the drawn river so sand bars
/// show there; it never reaches past the straight channel, so the drawn water and banks
/// stay inside the river corridor the sim keeps open.
fn channel(p: Vec2) -> f32 {
    let n = fbm(p * 0.005, 2, 21) * 12.;
    let straight = smoothstep(122., 50., river_distance(p) + n);
    let bent = smoothstep(122., 50., thalweg_distance(p) + n);
    straight.min(bent)
}

fn edge_distance(p: Vec2) -> f32 {
    p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y)
}

fn base_distance(p: Vec2) -> f32 {
    BASES.iter().map(|b| p.distance(*b)).fold(f32::MAX, f32::min)
}

/// 2D heights are exaggerated so plateau cliffs read at RTS camera distance
/// (a 62-unit plateau stands about 2 m, roughly a hero's height).
const HEIGHT_X: f32 = 1.6;
/// River bed depth (metres): units wade knee-deep where they cross off the bridges.
const BED: f32 = -0.8;

/// Bridge half-length along the crossing and half-width, in sim units.
pub const BRIDGE_HALF_LEN: f32 = 128.;
pub const BRIDGE_HALF_W: f32 = 62.;
/// Deck height at the ends (metres); the stone mid bridge arches higher in the middle.
pub const DECK: f32 = 0.1;

/// Walkable deck height (metres) at `p` if it is on a bridge.
pub fn deck_height(p: Vec2) -> Option<f32> {
    let along = vec2(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
    let side = vec2(-along.y, along.x);
    for (i, c) in lay().bridges.iter().enumerate() {
        let q = p - *c;
        let t = q.dot(along);
        let w = q.dot(side);
        if t.abs() <= BRIDGE_HALF_LEN && w.abs() <= BRIDGE_HALF_W {
            let k = t / BRIDGE_HALF_LEN;
            let arch = if i == 1 { 0.35 } else { 0.15 };
            return Some(DECK + arch * (1. - k * k));
        }
    }
    None
}

/// Terrain height in metres at sim point `p` (the ground mesh; bridges are separate).
fn height(p: Vec2) -> f32 {
    let lane_d = lane_distance(p);
    let river_d = river_distance(p);
    let edge = edge_distance(p);
    // the 2D layout: plateaus, base plazas and the cliff band along the map edge
    let mut h = layout2d::elevation_at(p) * SCALE * HEIGHT_X;
    // hills beyond the playable square
    let rim = smoothstep(60., -420., edge + fbm(p * 0.003, 3, 5) * 120.);
    h = h.max(rim * (3.2 + 2.4 * vnoise(p * 0.0021, 9)));
    // gentle rolling ground away from lanes and the river
    let open = smoothstep(120., 420., lane_d).min(smoothstep(140., 420., river_d));
    let bumps = fbm(p * 0.0011, 4, 3) * 0.3 + fbm(p * 0.006, 3, 4) * 0.08;
    let lane_w = smoothstep(200., 90., lane_d);
    h += bumps * (0.2 + 0.8 * open) * (1. - 0.9 * lane_w);
    h -= lane_w * 0.04;
    // the river channel
    h + (BED - h) * channel(p)
}

/// Splat weights at `p`: lane and trail dirt, river sand, base stone.
fn weights(p: Vec2) -> [f32; 3] {
    let n = fbm(p * 0.02, 3, 31);
    let lane = smoothstep(104., 60., lane_distance(p) + n * 26.);
    let trail = smoothstep(46., 24., layout2d::trail_dist(p) + n * 10.) * 0.85;
    // camp footpaths: narrower and fainter; the clearings get a worn patch
    let camp = layout2d::camp_dist(p);
    let trail = trail.max(smoothstep(34., 14., camp + n * 12.) * 0.6);
    let dirt = lane.max(trail);
    let sand = smoothstep(170., 115., river_distance(p) + n * 30.) * (1. - 0.6 * dirt);
    let plaza = smoothstep(330., 270., base_distance(p) + n * 24.);
    [dirt, sand, plaza]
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
    rim_trees: Vec<f32>,
    rocks: Vec<f32>,
    shrubs: Vec<f32>,
    grass: Vec<f32>,
    flowers: Vec<f32>,
    props: Vec<f32>,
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
                self.heights[j * w + i] = height(self.grid_point(i, j));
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
        let tau = std::f32::consts::TAU;
        self.trees.clear();
        self.rim_trees.clear();
        self.rocks.clear();
        self.shrubs.clear();
        // 1. every tree, rock and shrub of the 2D layout, where the 2D client draws it
        for (k, &(p, scale, kind)) in lay().props.iter().enumerate() {
            let (ki, y) = (k as i32, self.h_at(p));
            if y < WATER + 0.1 {
                continue;
            }
            let rot = hash(ki, 3, 16) * tau;
            match kind {
                0..=2 => {
                    // oak: broadleaf, pine: conifer (3: a 2D-layout pine, which the client
                    // may draw with the detailed forge model), alder: tall poplar
                    let variant = [0., 3., 2.][kind as usize];
                    Self::push_inst(&mut self.trees, p, y, scale / 52., rot, variant);
                }
                3 => {
                    let variant = (hash(ki, 4, 27) * 3.).floor();
                    Self::push_inst(&mut self.rocks, p, y - 0.05, scale / 38., rot, variant);
                }
                _ => Self::push_inst(&mut self.shrubs, p, y, scale / 20., rot, hash(ki, 5, 7)),
            }
        }
        // 2. thicken the 2D groves into WC3-style forest walls (only where 2D has trees),
        //    and forest the hills beyond the map edge where the 2D client draws nothing.
        //    The placement is shared with the sim's walkability grid (`layout::forest_fill`).
        for f in layout2d::forest_fill() {
            let y = self.h_at(f.pos);
            if y < WATER + 0.1 || self.slope_at(f.pos) > 1.0 {
                continue;
            }
            Self::push_inst(&mut self.trees, f.pos, y, f.scale, f.rot, f.variant);
        }
        // The shared layout forests the first 900 units beyond the map. Continue that
        // visual forest over the wider Godot-only skirt; these trees never affect nav.
        let step = 240.;
        let cells = (s / step).ceil() as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 81), hash(gx, gy, 82)) - Vec2::splat(0.5);
                let p = vec2(o, o)
                    + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit * 1.6) * step;
                let edge = edge_distance(p);
                if edge > -820. || edge < -EXT + 100. || hash(gx, gy, 83) < 0.22 {
                    continue;
                }
                let y = self.h_at(p);
                if y < WATER + 0.1 || self.slope_at(p) > 1.4 {
                    continue;
                }
                let scale = 0.8 + 0.65 * hash(gx, gy, 84);
                let variant = (hash(gx, gy, 85) * 4.).floor();
                Self::push_inst(&mut self.rim_trees, p, y, scale, hash(gx, gy, 86) * tau, variant);
            }
        }
        // 3. boulders on cliff faces and river banks
        let step = 95.;
        let cells = (s / step) as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 21), hash(gx, gy, 22)) - Vec2::splat(0.5);
                let p = vec2(o, o) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit) * step;
                if edge_distance(p) < -900. {
                    continue;
                }
                let lane_d = lane_distance(p);
                let river_d = river_distance(p);
                let slope = self.slope_at(p);
                let r = hash(gx, gy, 23);
                let bank = (river_d > 118. && river_d < 190.) as i32 as f32 * 0.12;
                let cliff = smoothstep(0.45, 0.9, slope) * 0.7;
                if r > bank + cliff
                    || lane_d < 130.
                    || deck_height(p).is_some()
                    || base_distance(p) < 340.
                    || structures.iter().any(|t| t.distance(p) < 160.)
                {
                    continue;
                }
                let y = self.h_at(p);
                // river banks keep small stones; the big boulders sit on cliffs
                let big = cliff > 0.3 && river_d > 210.;
                let scale = if big {
                    0.7 + 0.8 * hash(gx, gy, 24)
                } else {
                    0.35 + 0.5 * hash(gx, gy, 24) * hash(gx, gy, 25)
                };
                let rot = hash(gx, gy, 26) * tau;
                let variant = (hash(gx, gy, 27) * 3.).floor();
                Self::push_inst(&mut self.rocks, p, y - 0.08 * scale, scale, rot, variant);
            }
        }
        // 4. grass tufts and flowers on open grass inside the playable square
        self.grass.clear();
        self.flowers.clear();
        let step = 34.;
        let cells = ((SIZE + 600.) / step) as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 31), hash(gx, gy, 32)) - Vec2::splat(0.5);
                let p = vec2(-300., -300.) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit) * step;
                let [dirt, sand, plaza] = weights(p);
                let open = 1. - dirt.max(sand).max(plaza);
                let dens = 0.5 + 0.5 * fbm(p * 0.004, 3, 33);
                let r = hash(gx, gy, 34);
                if r > open * (0.25 + 0.75 * dens) || deck_height(p).is_some() {
                    continue;
                }
                let y = self.h_at(p);
                if y < WATER + 0.05 || self.slope_at(p) > 1.2 {
                    continue;
                }
                let rot = hash(gx, gy, 35) * tau;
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
        // 5. forest-edge props: bushes, stumps and small rocks where a grove meets open
        //    ground (lane edges, jungle trails and clearings). Only on ground the sim's
        //    walkability grid closes, so units never walk through one, a step in from open
        //    ground so the camera sees them, clear of trunks and of towers (200 units).
        self.props.clear();
        let nav = eclipse_lanes::nav::grid();
        let bucket = 64.;
        let nb = (SIZE / bucket) as i32 + 1;
        let mut trunks: Vec<Vec<Vec2>> = vec![vec![]; (nb * nb) as usize];
        for t in self.trees.chunks(6) {
            let q = vec2(t[0], t[2]) / SCALE;
            let (i, j) = ((q.x / bucket) as i32, (q.y / bucket) as i32);
            if i >= 0 && j >= 0 && i < nb && j < nb {
                trunks[(j * nb + i) as usize].push(q);
            }
        }
        let near_trunk = |p: Vec2, r: f32| {
            let (ci, cj) = ((p.x / bucket) as i32, (p.y / bucket) as i32);
            (cj - 1..=cj + 1).any(|j| {
                (ci - 1..=ci + 1).any(|i| {
                    i >= 0 && j >= 0 && i < nb && j < nb
                        && trunks[(j * nb + i) as usize].iter().any(|q| q.distance(p) < r)
                })
            })
        };
        let step = 40.;
        let cells = (SIZE / step) as i32;
        for gy in 0..cells {
            for gx in 0..cells {
                let jit = vec2(hash(gx, gy, 41), hash(gx, gy, 42)) - Vec2::splat(0.5);
                let p = (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit * 0.9) * step;
                if edge_distance(p) < 90. || nav.walkable(p) {
                    continue;
                }
                // open ground within 34 units: a step in from the grove's edge
                let open = (0..8).any(|k| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    nav.walkable(p + vec2(a.cos(), a.sin()) * 34.)
                });
                let r = hash(gx, gy, 43);
                if !open
                    || r > 0.62
                    || lane_distance(p) < 104.
                    || deck_height(p).is_some()
                    || structures.iter().any(|t| t.distance(p) < 200.)
                    || near_trunk(p, 24.)
                {
                    continue;
                }
                let y = self.h_at(p);
                if y < WATER + 0.1 || self.slope_at(p) > 1.4 {
                    continue;
                }
                let rot = hash(gx, gy, 44) * tau;
                let k = hash(gx, gy, 45);
                let (variant, scale) = if k < 0.5 {
                    (0., 0.7 + 0.45 * hash(gx, gy, 46))
                } else if k < 0.72 {
                    (1., 0.75 + 0.3 * hash(gx, gy, 46))
                } else {
                    (2. + (hash(gx, gy, 47) * 2.).floor(), 0.4 + 0.4 * hash(gx, gy, 46))
                };
                Self::push_inst(&mut self.props, p, y - 0.03, scale, rot, variant);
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
                let [dirt, sand, plaza] = weights(p);
                let slope = self.slope_at(p);
                let rock = smoothstep(0.42, 0.85, slope + fbm(p * 0.02, 2, 51) * 0.12);
                let k = (j * n + i) * 4;
                self.splat[k] = (dirt * 255.) as u8;
                self.splat[k + 1] = (sand * 255.) as u8;
                self.splat[k + 2] = (rock * 255.) as u8;
                self.splat[k + 3] = (plaza * 255.) as u8;
                let meadow = 0.5 + 0.5 * fbm(p * 0.0025, 3, 61);
                let wet = smoothstep(210., 120., river_distance(p));
                // the river's deepest line, for the water's depth colour and the bed's shade
                let deep = if wet > 0. {
                    (1. - smoothstep(0., 90., thalweg_distance(p))) * channel(p)
                } else {
                    0.
                };
                self.aux[k] = (shade[j * n + i] * 255.) as u8;
                self.aux[k + 1] = (meadow * 255.) as u8;
                self.aux[k + 2] = (wet * 255.) as u8;
                self.aux[k + 3] = (deep * 255.) as u8;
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

    /// Walkable height in metres at sim point (x, y): the ground, or a bridge deck.
    #[func]
    fn height(&self, x: f32, y: f32) -> f32 {
        let p = vec2(x, y);
        let g = self.h_at(p);
        deck_height(p).map_or(g, |d| d.max(g))
    }
    /// Ground height without bridges.
    #[func]
    fn ground(&self, x: f32, y: f32) -> f32 {
        self.h_at(vec2(x, y))
    }
    /// Bridge centres (x, y pairs), top / mid / bottom lane; all span the river along the
    /// (1, -1) diagonal. Index 1 is the stone bridge.
    #[func]
    fn bridges() -> PackedFloat32Array {
        lay().bridges.iter().flat_map(|b| [b.x, b.y]).collect()
    }
    /// Bridge half-length, half-width (sim units), end deck height and arch heights (m).
    #[func]
    fn bridge_dims() -> PackedFloat32Array {
        PackedFloat32Array::from(&[BRIDGE_HALF_LEN, BRIDGE_HALF_W, DECK, 0.15, 0.35])
    }
    /// Lane shrines: x, y, lane, node (4 floats each).
    #[func]
    fn landmarks() -> PackedFloat32Array {
        lay()
            .landmarks
            .iter()
            .flat_map(|(p, l, n)| [p.x, p.y, *l as f32, *n as f32])
            .collect()
    }
    /// Jungle plateaus: centre x, y, radii x, y, height in metres (5 floats each).
    #[func]
    fn plateaus() -> PackedFloat32Array {
        lay()
            .plateaus
            .iter()
            .flat_map(|(c, r, h)| [c.x, c.y, r.x, r.y, h * SCALE * HEIGHT_X])
            .collect()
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
    /// RGBA8: forest shade, meadow tint, river wetness, nearness to the river's deepest line.
    #[func]
    fn aux_bytes(&self) -> PackedByteArray {
        PackedByteArray::from(self.aux.as_slice())
    }
    #[func]
    fn splat_size(&self) -> i64 {
        self.splat_res as i64
    }

    /// Instances, 6 floats each: x, y, z (metres), scale, rotation, variant.
    /// `kind` is "trees", the Godot-only low-detail "rim_trees", "rocks", "shrubs",
    /// "grass", "flowers" or "props". Tree variants:
    /// 0 broadleaf, 1 pine, 2 poplar, 3 a pine of the 2D layout (rather than forest filler).
    /// Props (forest-edge dressing): 0 bush, 1 stump, 2 and 3 small rocks.
    #[func]
    fn scatter(&self, kind: GString) -> PackedFloat32Array {
        let v = match kind.to_string().as_str() {
            "trees" => &self.trees,
            "rim_trees" => &self.rim_trees,
            "rocks" => &self.rocks,
            "shrubs" => &self.shrubs,
            "grass" => &self.grass,
            "flowers" => &self.flowers,
            "props" => &self.props,
            _ => return PackedFloat32Array::new(),
        };
        PackedFloat32Array::from(v.as_slice())
    }
}
