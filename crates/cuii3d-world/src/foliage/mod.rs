//! Foliage System — Procedural vegetation placement and rendering.
//!
//! ## Architecture
//! - **FoliageType**: Individual foliage type definition
//! - **FoliageCluster**: Group of foliage instances
//! - **FoliageLayer**: Biome-specific layer with placement rules
//! - **FoliagePlacement**: Procedural placement engine
//! - **FoliageRenderer**: GPU instanced rendering

pub mod placement;
pub mod types;

pub use placement::FoliagePlacement;
pub use types::{FoliageCluster, FoliageInstance, FoliageLayer, FoliageType, InteractiveFoliage};
