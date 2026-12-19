//! The battlefield layout, from the simulation crate (`eclipse_lanes::layout`, which
//! compiles the 2D client's `src/terrain.rs`): river, jungle trails, plateaus, base
//! plazas, bridges, lane shrines and every tree, rock and shrub. The sim's walkability
//! grid (`eclipse_lanes::nav`) is built from the same layout, filler trees included
//! (`forest_fill`), so units collide with exactly the forest the 3D client draws.
pub use eclipse_lanes::layout::{camp_dist, elevation_at, forest_fill, layout, trail_dist, Layout};
