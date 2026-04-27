//! Asset provider implementation for the Cuii3D engine.

use std::sync::Mutex;
use wgpu::{Device, Queue};
use cuii3d_common::asset_types::{AssetProvider, Texture, Mesh};
use cuii3d_ecs::Handle;

pub struct AssetSystem;

impl AssetProvider for AssetSystem {
    fn load_texture(&self, _path: &str) -> Option<Texture> {
        None
    }
    fn load_mesh(&self, _path: &str) -> Option<Mesh> {
        None
    }
}

impl AssetSystem {
    pub fn new() -> Self {
        Self
    }
}
