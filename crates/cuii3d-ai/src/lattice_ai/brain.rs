use cuii3d_common::physics_types::{ProviderType, RigidBodyHandle};
use cuii3d_common::DynamicsProvider;
use std::collections::HashMap;
use std::path::PathBuf;

/// Manages the neural dynamics models for Lattice entities.
pub struct LatticeBrain {
    /// Maps entity handles to their specific model paths.
    model_registry: HashMap<RigidBodyHandle, PathBuf>,
    /// Confidence threshold for switching from Shadow -> Neural mode.
    emergence_threshold: f32,
}

impl LatticeBrain {
    pub fn new(threshold: f32) -> Self {
        Self {
            model_registry: HashMap::new(),
            emergence_threshold: threshold,
        }
    }

    /// Register a Lattice entity with a specific dynamics model.
    pub fn register_entity(&mut self, handle: RigidBodyHandle, model_path: PathBuf) {
        self.model_registry.insert(handle, model_path);
    }

    /// Process the current divergence metrics and evolve the dynamics mode.
    /// This is where the "emergence" happens: if a model is accurate enough,
    /// we switch it to drive the physics.
    pub fn evolve_dynamics(
        &self,
        world: &mut dyn DynamicsProvider,
        divergence_metrics: &HashMap<RigidBodyHandle, f32>,
    ) {
        for (handle, divergence) in divergence_metrics {
            if *divergence < self.emergence_threshold {
                // The neural model has "emerged" as a stable replacement for analytical physics
                world.set_provider_type(*handle, ProviderType::Neural);
            }
        }
    }

    pub fn get_model_path(&self, handle: &RigidBodyHandle) -> Option<&PathBuf> {
        self.model_registry.get(handle)
    }
}
