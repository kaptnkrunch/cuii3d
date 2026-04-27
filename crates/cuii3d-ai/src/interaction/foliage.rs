//! Interactive foliage system
//!
//! Implements wind and player-driven movement for foliage.

use cuii3d_ecs::world::World;

/// Foliage interaction state for ECS
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FoliageInteraction {
    pub sway_amount: f32,
    pub push_direction: [f32; 3],
    pub recovery_rate: f32,
}

pub struct FoliageSystem;

impl FoliageSystem {
    pub fn new() -> Self {
        Self
    }

    /// Pushes foliage in a certain direction
    pub fn push_foliage(&self, world: &mut World, entity: u32, direction: [f32; 3], force: f32) {
        if let Some(foliage) = world.get_mut::<FoliageInteraction>(entity) {
            foliage.push_direction = direction;
            foliage.sway_amount = force;
        }
    }

    /// Updates foliage recovery over time
    pub fn update(&self, world: &mut World, delta_time: f32) {
        if let Some(storage) = world.storage_mut::<FoliageInteraction>() {
            for (_entity, foliage) in storage.iter_mut() {
                foliage.sway_amount =
                    (foliage.sway_amount - foliage.recovery_rate * delta_time).max(0.0);
            }
        }
    }
}

// Rust guideline compliant 2026-02-21
