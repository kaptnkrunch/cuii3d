//! Replication module - ECS to network synchronization

use cuii3d_ecs::entity::Entity;
use cuii3d_ecs::world::World;
use crate::snapshot::{snapshot_world, WorldState};
use glam::Vec3;
use std::collections::HashMap;

/// Replication configuration
#[derive(Debug, Clone)]
pub struct ReplicationConfig {
    pub tick_rate: u32,
    pub snapshot_interval: u32,
    pub enable_delta_compression: bool,
    pub enable_interest_management: bool,
}

impl Default for ReplicationConfig {
    fn default() -> Self {
        Self {
            tick_rate: 60,
            snapshot_interval: 2, // Every 2 ticks
            enable_delta_compression: true,
            enable_interest_management: false,
        }
    }
}

/// Replication state
#[derive(Debug)]
pub struct Replication {
    config: ReplicationConfig,
    tick_count: u32,
    last_snapshot: Option<WorldState>,
    client_states: HashMap<Entity, ClientState>,
}

/// State for a specific client
#[derive(Debug, Clone)]
pub struct ClientState {
    pub entity: Entity,
    pub last_acked_tick: u32,
    pub interest_area: Option<InterestArea>,
}

/// Area of interest for a client
#[derive(Debug, Clone)]
pub struct InterestArea {
    pub center: glam::Vec3,
    pub radius: f32,
}

impl Replication {
    pub fn new(config: ReplicationConfig) -> Self {
        Replication {
            config,
            tick_count: 0,
            last_snapshot: None,
            client_states: HashMap::new(),
        }
    }

    /// Advance the replication system
    pub fn tick(&mut self, world: &World) -> Option<WorldState> {
        self.tick_count += 1;

        // Check if we should send a snapshot
        if self
            .tick_count
            .is_multiple_of(self.config.snapshot_interval)
        {
            let snapshot = snapshot_world(
                world,
                self.tick_count,
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs_f64(),
            );

            self.last_snapshot = Some(snapshot.clone());
            return Some(snapshot);
        }

        None
    }

    /// Get delta from last snapshot
    pub fn get_delta(&self, current: &WorldState) -> Option<crate::snapshot::SnapshotDelta> {
        self.last_snapshot
            .as_ref()
            .map(|last| crate::snapshot::compute_delta(current, last))
    }

    /// Register a new client
    pub fn register_client(&mut self, entity: Entity) {
        self.client_states.insert(
            entity,
            ClientState {
                entity,
                last_acked_tick: 0,
                interest_area: None,
            },
        );
    }

    /// Unregister a client
    pub fn unregister_client(&mut self, entity: Entity) {
        self.client_states.remove(&entity);
    }

    /// Update client interest area
    pub fn set_interest_area(&mut self, entity: Entity, area: Option<InterestArea>) {
        if let Some(client) = self.client_states.get_mut(&entity) {
            client.interest_area = area;
        }
    }

    /// Filter entities by interest area
    pub fn filter_by_interest(&self, world: &World, client_entity: Entity) -> Vec<Entity> {
        if let Some(client) = self.client_states.get(&client_entity) {
            if let Some(area) = &client.interest_area {
                return world
                    .entities()
                    .iter()
                    .filter(|&&e| {
                                if let Some(transform) = world.get::<cuii3d_ecs::Transform>(e) {
                                    Vec3::from_slice(&transform.position).distance(area.center) <= area.radius
                                } else {
                                    false
                                }

                    })
                    .copied()
                    .collect();
            }
        }

        world.entities().to_vec()
    }
}

impl Default for Replication {
    fn default() -> Self {
        Self::new(ReplicationConfig::default())
    }
}
