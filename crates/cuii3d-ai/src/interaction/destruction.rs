//! Structural destruction system
//!
//! Implements a stress-based system for cascading structural failure.

use cuii3d_ecs::world::World;

/// Structural stability component for ECS
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StructuralStability {
    pub stress: f32,
    pub threshold: f32,
    pub connected_entities: Vec<u32>,
}

pub struct DestructionSystem;

impl DestructionSystem {
    pub fn new() -> Self {
        Self
    }

    /// Applies stress to a structural element
    pub fn apply_stress(&self, world: &mut World, entity: u32, amount: f32) {
        if let Some(stability) = world.get_mut::<StructuralStability>(entity) {
            stability.stress += amount;
            if stability.stress >= stability.threshold {
                self.collapse(world, entity);
            }
        }
    }

    /// Handles the collapse of a structural element and propagates stress
    fn collapse(&self, world: &mut World, entity: u32) {
        let connected = if let Some(stability) = world.get::<StructuralStability>(entity) {
            stability.connected_entities.clone()
        } else {
            return;
        };

        // Remove the collapsed entity from the world (or mark as destroyed)
        // For this simplified version, we just remove the stability component
        world.remove::<StructuralStability>(entity);

        // Propagate stress to connected entities
        for connected_entity in connected {
            self.apply_stress(world, connected_entity, 20.0); // Propagation amount
        }
    }
}

// Rust guideline compliant 2026-02-21
