#[deny(warnings)]
pub use cuii3d_common::asset_types::AssetProviderFactory;
pub mod gltf;
pub mod hdri;
pub mod mesh_loader;
pub mod mlp_decoder;
pub mod ntc;
pub mod texture;
pub mod baker;
pub mod asset_system;
pub mod factory;
pub mod hot_reload;
pub mod asset_defaults;

pub use asset_defaults::*;
