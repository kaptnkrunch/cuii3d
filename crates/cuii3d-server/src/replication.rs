//! Server replication module - broadcasts world state to clients

use cuii3d_world::{World, Entity};
use cuii3d_world::Velocity as EcsVelocity;
use cuii3d_common::{Transform, Velocity};
use std::collections::{HashMap, HashSet};

/// State of an entity that has changed since the last tick.
#[derive(Clone, Debug)]
pub struct EntityDeltaState {
    pub transform: Option<Transform>,
    pub velocity: Option<Velocity>,
}

/// A delta of the world state for a specific tick.
#[derive(Clone, Debug)]
pub struct WorldDelta {
    pub tick: u32,
    pub changed_entities: HashMap<Entity, EntityDeltaState>,
}

/// Manages the replication of world state to connected clients.
pub struct ServerReplication {
    clients: HashSet<Entity>,
    deltas: HashMap<u32, WorldDelta>,
    max_history: u32,
}

impl ServerReplication {
    pub fn new() -> Self {
        Self {
            clients: HashSet::new(),
            deltas: HashMap::new(),
            max_history: 120, // Keep 2 seconds of history at 60Hz
        }
    }

    pub fn register_client(&mut self, entity: Entity) {
        self.clients.insert(entity);
    }

    pub fn unregister_client(&mut self, entity: Entity) {
        self.clients.remove(&entity);
    }

    /// Analyzes the world and creates a delta of changed entities for this tick.
    pub fn tick(&mut self, world: &World, tick: u32) {
        let mut changed = HashMap::new();

        // In a full implementation, we would compare against the previous tick.
        for entity in world.entities() {
            let mut changed_this_entity = false;
            let mut state = EntityDeltaState {
                transform: None,
                velocity: None,
            };

            if let Some(transform) = world.get::<Transform>(*entity) {
                state.transform = Some(Transform {
                    position: transform.position,
                    rotation: transform.rotation,
                    scale: transform.scale,
                });
                changed_this_entity = true;
            }

            if let Some(velocity) = world.get::<EcsVelocity>(*entity) {
                state.velocity = Some(Velocity {
                    linear: velocity.linear.into(),
                    angular: velocity.angular.into(),
                });
                if changed_this_entity {
                    changed_this_entity = true;
                }
            }

            if changed_this_entity {
                changed.insert(*entity, state);
            }
        }

        self.deltas.insert(tick, WorldDelta {
            tick,
            changed_entities: changed,
        });

        // Prune old history
        if self.deltas.len() > self.max_history as usize {
            let oldest_tick = tick.saturating_sub(self.max_history);
            self.deltas.retain(|&t, _| t > oldest_tick);
        }
    }

    pub fn get_delta_for_tick(&self, tick: u32) -> Option<&WorldDelta> {
        self.deltas.get(&tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replication_lifecycle() {
        let mut rep = ServerReplication::new();
        let world = World::new();
        
        rep.register_client(1);
        rep.tick(&world, 1);
        
        assert!(rep.get_delta_for_tick(1).is_some());
        
        rep.unregister_client(1);
        assert!(!rep.clients.contains(&1));
    }
}
