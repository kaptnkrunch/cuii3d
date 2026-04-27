//! Physics types shared across the engine to avoid circular dependencies.

/// Alias for a handle to a rigid body in the physics engine.
/// This allows other systems to reference physics entities without depending on the full physics engine.
pub type RigidBodyHandle = u32;

pub trait DynamicsProvider: Send + Sync {
    fn get_velocity(&self, entity: u64) -> [f32; 3];
    fn set_provider_type(&mut self, handle: u32, provider_type: ProviderType);
}

/// Types of dynamics providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderType {
    Analytical,
    Neural,
    Shadow,
}

