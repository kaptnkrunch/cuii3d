//! Asset loading interfaces for the Cuii3D engine.
//!
//! These traits abstract the underlying asset storage and loading mechanism,
//! allowing for easy switching between local disk, network, or embedded assets.
//! 
//! 

/// Marker type for Texture assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Texture;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssetMesh {
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mesh {
    pub id: u64,
}

pub trait AssetProvider: Send + Sync {
    fn load_texture(&self, path: &str) -> Option<Texture>;
    fn load_mesh(&self, path: &str) -> Option<Mesh>;
}

pub trait AssetProviderFactory: Send + Sync {
    fn create_provider(&self) -> Box<dyn AssetProvider>;
}
