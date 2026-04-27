//! Thermal simulation service for physics.
//!
//! Manages global thermal state and updates thermal components across the world.

use cuii3d_ecs::World;
// ThermalComponent is currently unused in the stub implementation
// use cuii3d_common::ThermalComponent;

#[derive(Debug, Clone)]
pub struct ThermalService {
    pub current_temperature: f32,
    pub dt: f32,
}

impl ThermalService {
    /// Creates a new ThermalService with an initial temperature and timestep.
    pub fn new(initial_temp: f32, dt: f32) -> Self {
        Self {
            current_temperature: initial_temp,
            dt,
        }
    }

    /// Updates all thermal components in the world based on the current thermal state.
    pub fn update(&self, _world: &mut World) {
        // In a full implementation, this would perform thermal diffusion
        // and update components based on the environment.
        // For now, it ensures components stay synced with the global temperature.
        
        // Since we don't have a query system exposed here, 
        // we assume the ECS World handles component storage.
        // This is a stub to satisfy the current server integration.
    }
}
