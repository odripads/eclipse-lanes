//! GDExtension bridge between the Godot 3D client and the `eclipse_lanes` simulation.
//!
//! The simulation stays the single source of gameplay truth: Godot only reads packed
//! snapshots and sends player orders. See `godot/README.md` for the data layout.
use godot::prelude::*;

mod bridge;
mod layout2d;
mod terrain;

/// `src/terrain.rs` (included by `layout2d`) names the map constants `crate::contract`.
mod contract {
    pub use eclipse_lanes::contract::*;
}

struct EclipseExtension;

#[gdextension]
unsafe impl ExtensionLibrary for EclipseExtension {}
