//! ECS domain types shared across the engine.


/// Velocity component - linear and angular velocity for physics/prediction
#[derive(Debug, Clone, Default)]
pub struct Velocity {
    pub linear: [f32; 3],
    pub angular: [f32; 3],
}

/// Render component - links an entity to a mesh and material for rendering
#[derive(Debug, Clone, Copy, Default)]
pub struct RenderComponent {
    pub mesh_id: u32,
    pub material_id: u32,
}

/// Marker type for ECS meshes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EcsMesh;

/// Transformation component - position, rotation, and scale
#[derive(Debug, Clone, Copy, Default)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 4], // Quaternion
    pub scale: [f32; 3],
}

