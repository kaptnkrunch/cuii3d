//! ECS domain types shared across the engine.

use std::marker::PhantomData;

/// Generic handle to a resource
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Handle<T> {
    pub id: u64,
    pub _phantom: PhantomData<T>,
}

impl<T> Handle<T> {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            _phantom: PhantomData,
        }
    }
}

/// Render component for entity rendering
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderComponent {
    pub mesh_id: u32,
    pub material_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EcsMesh;

