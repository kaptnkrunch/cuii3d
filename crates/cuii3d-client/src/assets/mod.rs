//! glTF 2.0 asset loading for RustEngine
//!
//! Supports:
//! - .gltf (JSON + external .bin)
//! - .glb (binary single-file)
//! - PBR materials (metallic-roughness)
//! - Textures (PNG, JPG, HDR via image crate)
//! - Async loading pipeline
//! - Draco compression
//! - KTX2 texture compression
//! - LOD system
//! - Material instancing & draw call optimization
//! - Asset hot reloading
//! 
pub mod gltf_loader;
pub mod gltf_impl;
pub mod texture_loader;
pub mod mesh_builder;
pub mod mesh_loader;
pub mod async_loader;
pub mod draco;
pub mod ktx2;
pub mod lod;
pub mod material_instancing;
pub mod bvh;
pub mod gltf_renderer;
pub mod watcher;
pub mod streaming;

#[cfg(test)]
mod tests;

pub use bvh::*;

pub mod manager;

