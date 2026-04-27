//! World snapshot module - state serialization for networking

use cuii3d_ecs::entity::Entity;
use cuii3d_ecs::world::World;
use cuii3d_math::quantize::{QuantizedTransform, QuantizedVelocity};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Snapshot of the world state at a specific tick
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub tick: u32,
    pub timestamp: f64,
    pub entity_states: HashMap<Entity, EntityState>,
}

/// State of a single entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    pub entity: Entity,
    pub transform: Option<QuantizedTransform>,
    pub velocity: Option<QuantizedVelocity>,
    pub mesh_id: Option<u32>,
    pub material_id: Option<u32>,
    pub components: HashMap<String, Vec<u8>>,
}

/// Create a snapshot from the world
pub fn snapshot_world(world: &World, tick: u32, timestamp: f64) -> WorldState {
    let mut entity_states = HashMap::new();

    for &entity in world.entities() {
        let mut state = EntityState {
            entity,
            transform: None,
            velocity: None,
            mesh_id: None,
            material_id: None,
            components: HashMap::new(),
        };

        // Extract transform if present
        if let Some(transform) = world.get::<cuii3d_ecs::Transform>(entity) {
            state.transform = Some(QuantizedTransform::from_components(
                Vec3::from_slice(&transform.position),
                glam::Quat::from_array(transform.rotation),
                Vec3::from_slice(&transform.scale),
            ));
        }


        entity_states.insert(entity, state);
    }

    WorldState {
        tick,
        timestamp,
        entity_states,
    }
}

/// Interpolate between two snapshots
pub fn interpolate_states(prev: &WorldState, next: &WorldState, alpha: f32) -> WorldState {
    let mut interpolated = WorldState {
        tick: next.tick,
        timestamp: next.timestamp,
        entity_states: HashMap::new(),
    };

    for (entity, next_state) in &next.entity_states {
        if let Some(prev_state) = prev.entity_states.get(entity) {
            let mut state = EntityState {
                entity: *entity,
                transform: None,
                velocity: None,
                mesh_id: next_state.mesh_id,
                material_id: next_state.material_id,
                components: next_state.components.clone(),
            };

            // Interpolate transform
            if let (Some(prev_t), Some(next_t)) = (&prev_state.transform, &next_state.transform) {
                let (prev_pos, prev_rot, prev_scale) = prev_t.to_components();
                let (next_pos, next_rot, next_scale) = next_t.to_components();

                use cuii3d_math::interpolate::{lerp_quat, lerp_vec3};

                state.transform = Some(QuantizedTransform::from_components(
                    lerp_vec3(prev_pos, next_pos, alpha),
                    lerp_quat(prev_rot, next_rot, alpha),
                    lerp_vec3(prev_scale, next_scale, alpha),
                ));
            }

            interpolated.entity_states.insert(*entity, state);
        } else {
            interpolated
                .entity_states
                .insert(*entity, next_state.clone());
        }
    }

    interpolated
}

/// Delta compression between two snapshots
pub fn compute_delta(current: &WorldState, previous: &WorldState) -> SnapshotDelta {
    let mut changed_entities = Vec::new();

    for (entity, current_state) in &current.entity_states {
        if let Some(prev_state) = previous.entity_states.get(entity) {
            // Check if state changed
            if current_state.transform != prev_state.transform {
                changed_entities.push((*entity, current_state.clone()));
            }
        } else {
            // New entity
            changed_entities.push((*entity, current_state.clone()));
        }
    }

    // Find removed entities
    let mut removed_entities = Vec::new();
    for entity in previous.entity_states.keys() {
        if !current.entity_states.contains_key(entity) {
            removed_entities.push(*entity);
        }
    }

    SnapshotDelta {
        tick: current.tick,
        timestamp: current.timestamp,
        changed_entities,
        removed_entities,
    }
}

/// Delta between two snapshots
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDelta {
    pub tick: u32,
    pub timestamp: f64,
    pub changed_entities: Vec<(Entity, EntityState)>,
    pub removed_entities: Vec<Entity>,
}
