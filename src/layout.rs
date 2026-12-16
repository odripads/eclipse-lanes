//! The battlefield layout, shared by the simulation and both clients: river,
//! jungle trails, plateaus, base plazas, bridges, lane shrines and every tree, rock
//! and shrub. It compiles the 2D client's `terrain.rs` unchanged and reads only its
//! generators (the 2D drawing code in it is never called from here).
//!
//! `forest_fill()` places the trees the 3D client adds to thicken the 2D groves into
//! forest walls, so the walkability grid (`nav`) blocks exactly the trunks the
//! player sees.
#![allow(dead_code, unused_imports, clippy::all)]

include!("terrain.rs");

#[path = "tiers.rs"]
pub mod tiers;
pub use tiers::{tier_at, HIGH, LOW, MID};

/// Map layout in sim units.
pub struct Layout {
    /// River centre line.
    pub river: Vec<Vec2>,
    /// Jungle trails linking the side lanes to the middle.
    pub trails: Vec<Vec<Vec2>>,
    /// Raised jungle plateaus: (centre, radii, height).
    pub plateaus: Vec<(Vec2, Vec2, f32)>,
    /// Lane river crossings, top / mid / bottom; the mid bridge is stone, the others timber.
    pub bridges: Vec<Vec2>,
    /// Lane shrines beside lane nodes 1 and 3: (position, lane, node).
    pub landmarks: Vec<(Vec2, usize, usize)>,
    /// Scenery: (position, scale, kind), kind 0 oak, 1 pine, 2 alder, 3 rock, 4 shrub.
    pub props: Vec<(Vec2, f32, u8)>,
}

pub fn layout() -> Layout {
    let props = PropRegistry::new()
        .buckets
        .iter()
        .flatten()
        .filter_map(|p| {
            let kind = match p.kind {
                PropKind::Tree(TreeKind::Oak) => 0,
                PropKind::Tree(TreeKind::Pine) => 1,
                PropKind::Tree(TreeKind::Alder) => 2,
                PropKind::Rock => 3,
                PropKind::Shrub => 4,
                PropKind::Landmark(_, _) => return None,
            };
            Some((p.pos, p.scale, kind))
        })
        .collect();
    Layout {
        river: RIVER.to_vec(),
        trails: TRAILS.iter().map(|t| t.to_vec()).collect(),
        plateaus: PLATEAUS
            .iter()
            .map(|p| (p.center, p.radii, tiers::TIER_H[2]))
            .collect(),
        bridges: vec![LANES[0][2], LANES[1][2], LANES[2][2]],
        landmarks: (0..LANES.len())
            .flat_map(|lane| [1, 3].map(|node| (landmark_position(lane, node), lane, node)))
            .collect(),
        props,
    }
}

/// The layout, built once per process.
pub fn lay() -> &'static Layout {
    static L: std::sync::OnceLock<Layout> = std::sync::OnceLock::new();
    L.get_or_init(layout)
}

/// Ground height (2D elevation units) at `p`: the height tiers (river, lanes and jungle,
/// base and ledge plateaus, their cliffs and ramps; see `tiers`) and the map rim.
pub fn elevation_at(p: Vec2) -> f32 {
    elevation(p)
}

/// Distance to the nearest jungle trail.
/// The four jungle trails, as waypoints from a lane into the jungle: Dawn's top
/// and bottom, then Dusk's top and bottom (`terrain.rs`).
pub fn trails() -> [&'static [Vec2]; 4] {
    TRAILS
}

/// The jungle footpaths on Dawn's side, as waypoints (Dusk's are their mirror
/// images across the river): into the camps, down from the jungle ledges' ramps, and
/// from the river through the forest to the top lane (`terrain.rs`).
pub fn camp_paths() -> &'static [&'static [Vec2]] {
    &CAMP_PATHS
}

pub fn trail_dist(p: Vec2) -> f32 {
    trail_distance(p)
}

/// Distance to the nearest jungle-camp footpath, or out of the nearest camp
/// clearing or the river boss's pit (0 inside one).
pub fn camp_dist(p: Vec2) -> f32 {
    camp_distance(p)
}

/// Distance to the nearest lane centre line.
pub fn lane_dist(p: Vec2) -> f32 {
    lane_distance(p)
}

/// Distance to the river centre line.
pub fn river_dist(p: Vec2) -> f32 {
    path_distance(p, &RIVER)
}

/// A filler tree: position (sim units), model scale, yaw (radians) and look
/// (0 broadleaf, 1 conifer, 2 tall poplar). `inside` is false for the hill
/// forest beyond the playable square.
#[derive(Clone, Copy, Debug)]
pub struct Filler {
    pub pos: Vec2,
    pub scale: f32,
    pub rot: f32,
    pub variant: f32,
    pub inside: bool,
}

/// Terrain margin the 3D client draws past every map edge, in sim units.
pub const RIM: f32 = 900.;

/// Trees that thicken the 2D groves into forest walls (only where the 2D layout
/// has trees, 48-125 units from one) and forest the hills beyond the map edge.
/// The 3D client draws these where its ground is dry and not too steep.
pub fn forest_fill() -> &'static [Filler] {
    static F: std::sync::OnceLock<Vec<Filler>> = std::sync::OnceLock::new();
    F.get_or_init(build_fill)
}

fn build_fill() -> Vec<Filler> {
    let structures: Vec<Vec2> = (0..2)
        .flat_map(|t| {
            (0..3).flat_map(move |l| {
                (0..crate::sim::TOWERS_PER_LANE).map(move |tier| crate::sim::tower_pos(t, l, tier))
            })
        })
        .chain(BASES)
        .collect();
    let lay = lay();
    let shrines: Vec<Vec2> = lay.landmarks.iter().map(|l| l.0).collect();
    // coarse buckets over the 2D trees, for "how far is the nearest one"
    let cell = 160.;
    let n = (SIZE / cell) as usize + 1;
    let mut cells: Vec<Vec<Vec2>> = vec![vec![]; n * n];
    for &(p, _, kind) in &lay.props {
        if kind <= 2 {
            let (i, j) = ((p.x / cell) as usize, (p.y / cell) as usize);
            cells[j.min(n - 1) * n + i.min(n - 1)].push(p);
        }
    }
    let nearest = |p: Vec2| {
        let (ci, cj) = ((p.x / cell) as i32, (p.y / cell) as i32);
        let mut best = cell;
        for j in cj - 1..=cj + 1 {
            for i in ci - 1..=ci + 1 {
                if i < 0 || j < 0 || i >= n as i32 || j >= n as i32 {
                    continue;
                }
                for q in &cells[j as usize * n + i as usize] {
                    best = best.min(p.distance(*q));
                }
            }
        }
        best
    };
    let edge = |p: Vec2| p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y);
    let base_d = |p: Vec2| {
        BASES
            .iter()
            .map(|b| p.distance(*b))
            .fold(f32::MAX, f32::min)
    };
    let (o, s) = (-RIM, SIZE + 2. * RIM);
    let tau = std::f32::consts::TAU;
    let step = 70.;
    let count = (s / step) as i32;
    let mut out = vec![];
    for gy in 0..count {
        for gx in 0..count {
            let jit = vec2(hash(gx, gy, 11), hash(gx, gy, 12)) - Vec2::splat(0.5);
            let p = vec2(o, o) + (vec2(gx as f32, gy as f32) + Vec2::splat(0.5) + jit * 0.9) * step;
            let lane_d = lane_distance(p);
            let inside = edge(p) > 112.;
            if !inside {
                rim_trees(&mut out, p, gx, gy, step, &structures);
                continue;
            }
            let near = nearest(p);
            if near > 125. || near < 48. {
                continue;
            }
            // the shops' clearings stay open (`terrain.rs`)
            if near_shop(p) {
                continue;
            }
            if lane_d < 122.
                || river_dist(p) < 120.
                || trail_distance(p) < 56.
                || camp_distance(p) < 56.
                || base_d(p) < 300.
                || shrines.iter().any(|q| q.distance(p) < 130.)
            {
                continue;
            }
            let scale = 0.8 + 0.45 * hash(gx, gy, 15);
            if structures.iter().any(|t| t.distance(p) < 260.)
                || hash(gx, gy, 13) < 0.3
                || !tiers::keep_scenery(p, 0.7 * 52. * scale)
            {
                continue;
            }
            let r = hash(gx, gy, 14);
            let variant = if r < 0.3 {
                1.
            } else if r > 0.88 {
                2.
            } else {
                0.
            };
            let rot = hash(gx, gy, 16) * tau;
            out.push(Filler {
                pos: p,
                scale,
                rot,
                variant,
                inside,
            });
        }
    }
    out
}

/// The hill forest beyond the map edge for grid cell (gx, gy) at `p`: clumps and
/// clearings from low-frequency noise, spacing well off the grid, mixed silhouettes and
/// heights (a few old giants, a smaller companion beside some trees in the thick of a
/// clump). Only the 3D client draws it and the walkability grid ignores it, so every tree
/// stays outside the playable square (`edge > 112` is the grove filler's).
fn rim_trees(out: &mut Vec<Filler>, p: Vec2, gx: i32, gy: i32, step: f32, structures: &[Vec2]) {
    let edge = |p: Vec2| p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y);
    let base_d = |p: Vec2| {
        BASES
            .iter()
            .map(|b| p.distance(*b))
            .fold(f32::MAX, f32::min)
    };
    let tau = std::f32::consts::TAU;
    let q = p + (vec2(hash(gx, gy, 21), hash(gx, gy, 22)) - Vec2::splat(0.5)) * step * 0.8;
    let clump = fbm(q.x * 0.0021, q.y * 0.0021, 23);
    let keep = 0.18 + 0.82 * smoothstep(0.34, 0.6, clump);
    if hash(gx, gy, 13) > keep {
        return;
    }
    let mut push = |at: Vec2, scale: f32, variant: f32, rot: f32| {
        if edge(at) <= 112.
            && lane_distance(at) >= 260.
            && base_d(at) >= 700.
            && !structures.iter().any(|t| t.distance(at) < 260.)
        {
            out.push(Filler {
                pos: at,
                scale,
                rot,
                variant,
                inside: false,
            });
        }
    };
    // conifer stands and broadleaf stands, with strays of the other
    let kind = fbm(q.x * 0.0013 + 31., q.y * 0.0013 - 17., 24);
    let r = hash(gx, gy, 14);
    let variant = if r < smoothstep(0.38, 0.62, kind) * 0.85 + 0.08 {
        1.
    } else if r > 0.93 {
        2.
    } else {
        0.
    };
    let giant = if hash(gx, gy, 25) > 0.94 { 0.45 } else { 0. };
    let scale = 0.78 + 0.5 * hash(gx, gy, 15) + 0.3 * smoothstep(0.45, 0.75, clump) + giant;
    push(q, scale, variant, hash(gx, gy, 16) * tau);
    if clump > 0.55 && hash(gx, gy, 26) > 0.45 {
        let a = hash(gx, gy, 27) * tau;
        let at = q + vec2(a.cos(), a.sin()) * step * (0.42 + 0.2 * hash(gx, gy, 28));
        let v = if hash(gx, gy, 29) < 0.7 {
            variant
        } else {
            1. - variant.min(1.)
        };
        push(at, 0.62 + 0.3 * hash(gx, gy, 30), v, hash(gx, gy, 31) * tau);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rim_trees_stay_outside_the_playable_square() {
        let edge = |p: Vec2| p.x.min(p.y).min(SIZE - p.x).min(SIZE - p.y);
        let fill = forest_fill();
        let rim: Vec<_> = fill.iter().filter(|f| !f.inside).collect();
        assert!(rim.len() > 2000, "only {} rim trees", rim.len());
        for f in &rim {
            assert!(edge(f.pos) <= 112., "rim tree at {:?} is inside", f.pos);
        }
        for f in fill.iter().filter(|f| f.inside) {
            assert!(edge(f.pos) > 112.);
        }
    }
}
