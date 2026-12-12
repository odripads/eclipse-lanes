//! The 2D client's terrain module (`src/terrain.rs`), compiled here unchanged so both
//! clients build the same battlefield from one source: river, jungle trails, plateaus,
//! base plazas, bridges, lane shrines and every tree, rock and shrub. Only the read-only
//! `layout()` and `elevation_at()` below are used; the 2D drawing code is never called.
#![allow(dead_code, unused_imports, clippy::all)]

include!("../../../src/terrain.rs");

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
        plateaus: PLATEAUS.iter().map(|p| (p.center, p.radii, p.height)).collect(),
        bridges: vec![LANES[0][2], LANES[1][2], LANES[2][2]],
        landmarks: (0..LANES.len())
            .flat_map(|lane| [1, 3].map(|node| (landmark_position(lane, node), lane, node)))
            .collect(),
        props,
    }
}

/// Ground height (sim units) at `p`: jungle plateaus, raised base plazas and the map rim.
pub fn elevation_at(p: Vec2) -> f32 {
    elevation(p)
}

/// Distance to the nearest jungle trail.
pub fn trail_dist(p: Vec2) -> f32 {
    trail_distance(p)
}
