//! Authority module - component validation for network authority

use cuii3d_world::Entity;
use cuii3d_common::Transform;
use std::collections::HashMap;


/// World bounds for validation (in quantized units)
const WORLD_BOUND_MIN: f32 = -327.68;
const WORLD_BOUND_MAX: f32 = 327.67;

/// Maximum player speed in units per second (quantized)
const MAX_SPEED: f32 = 50.0;

/// Authority level for entities
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityLevel {
    Server, // Server-only (authoritative)
    Client, // Client-owned
    Shared, // Both can modify
}

/// Authority ownership record
#[derive(Debug, Clone)]
pub struct EntityAuthority {
    pub entity: Entity,
    pub owner: Entity, // Player entity
    pub level: AuthorityLevel,
}

/// Authority manager
#[derive(Debug, Default)]
pub struct AuthorityManager {
    authorities: HashMap<Entity, EntityAuthority>,
    last_positions: HashMap<Entity, (Transform, f64)>,
}

impl AuthorityManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set authority for an entity
    pub fn set_authority(&mut self, entity: Entity, owner: Entity, level: AuthorityLevel) {
        self.authorities.insert(
            entity,
            EntityAuthority {
                entity,
                owner,
                level,
            },
        );
    }

    /// Get authority for an entity
    pub fn get_authority(&self, entity: Entity) -> Option<&EntityAuthority> {
        self.authorities.get(&entity)
    }

    /// Check if a client can modify an entity
    pub fn can_client_modify(&self, entity: Entity, client_entity: Entity) -> bool {
        if let Some(auth) = self.authorities.get(&entity) {
            match auth.level {
                AuthorityLevel::Server => false,
                AuthorityLevel::Client => auth.owner == client_entity,
                AuthorityLevel::Shared => true,
            }
        } else {
            true // No authority set = assume shared
        }
    }

    /// Validate input from client
    pub fn validate_input(&mut self, entity: Entity, input: &Input, current_time: f64) -> bool {
        if let Some(auth) = self.authorities.get(&entity) {
            if auth.level == AuthorityLevel::Server {
                return false; // Server-only entities reject client input
            }
        }

        if let Some(position) = &input.position {
            let pos = glam::Vec3::from_array(position.position);

            if !pos.is_finite() {
                log::warn!(
                    "[Authority] Entity {} position {:?} is not finite",
                    entity,
                    pos
                );
                return false;
            }

            if pos.x < WORLD_BOUND_MIN
                || pos.x > WORLD_BOUND_MAX
                || pos.y < WORLD_BOUND_MIN
                || pos.y > WORLD_BOUND_MAX
                || pos.z < WORLD_BOUND_MIN
                || pos.z > WORLD_BOUND_MAX
            {
                log::warn!(
                    "[Authority] Entity {} position {:?} outside bounds [{}, {}]",
                    entity,
                    pos,
                    WORLD_BOUND_MIN,
                    WORLD_BOUND_MAX
                );
                return false;
            }

            if let Some((last_pos, last_time)) = self.last_positions.get(&entity) {
                let dt = current_time - last_time;
                if dt > 0.0 {
                     let last = glam::Vec3::from_array(last_pos.position);
                    let speed = (pos - last).length() / dt as f32;
                    if speed > MAX_SPEED {
                        log::warn!(
                            "[Authority] Entity {} speed {} exceeds max {}",
                            entity,
                            speed,
                            MAX_SPEED
                        );
                        return false;
                    }
                }
            }

            self.last_positions
                .insert(entity, (*position, current_time));
        }

        true
    }

    /// Remove authority for entity
    pub fn remove_authority(&mut self, entity: Entity) {
        self.authorities.remove(&entity);
    }
}

/// Player input message (simplified)
#[derive(Debug, Clone)]
pub struct Input {
    pub tick: u32,
    pub buttons: u32,
    pub position: Option<Transform>,
}

#[cfg(test)]
mod tests {
    use super::*;

    // T07: Authority tests

    #[test]
    fn test_set_and_get_authority() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(1, 100, AuthorityLevel::Client);
        let auth = mgr.get_authority(1).expect("should exist");
        assert_eq!(auth.level, AuthorityLevel::Client);
        assert_eq!(auth.owner, 100);
    }

    #[test]
    fn test_client_cannot_modify_server_entity() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(42, 0, AuthorityLevel::Server);
        assert!(
            !mgr.can_client_modify(42, 1),
            "client 1 must not modify server entity"
        );
    }

    #[test]
    fn test_client_can_modify_own_entity() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(5, 7, AuthorityLevel::Client);
        assert!(
            mgr.can_client_modify(5, 7),
            "owner should be able to modify"
        );
    }

    #[test]
    fn test_remove_authority() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(10, 1, AuthorityLevel::Shared);
        mgr.remove_authority(10);
        assert!(mgr.get_authority(10).is_none());
    }

    #[test]
    fn test_validate_position_in_bounds() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(1, 100, AuthorityLevel::Client);

        let pos = QuantizedTransform::from_components(
            glam::Vec3::new(10.0, 0.0, 20.0),
            glam::Quat::IDENTITY,
            glam::Vec3::ONE,
        );
        let input = Input {
            tick: 1,
            buttons: 0,
            position: Some(pos),
        };

        assert!(mgr.validate_input(1, &input, 1.0));
    }

    #[test]
    fn test_validate_speed_within_limit() {
        let mut mgr = AuthorityManager::new();
        mgr.set_authority(1, 100, AuthorityLevel::Client);

        let pos1 = QuantizedTransform::from_components(
            glam::Vec3::new(0.0, 0.0, 0.0),
            glam::Quat::IDENTITY,
            glam::Vec3::ONE,
        );
        let input1 = Input {
            tick: 1,
            buttons: 0,
            position: Some(pos1),
        };
        assert!(mgr.validate_input(1, &input1, 0.0));

        let pos2 = QuantizedTransform::from_components(
            glam::Vec3::new(0.0, 0.0, 10.0),
            glam::Quat::IDENTITY,
            glam::Vec3::ONE,
        );
        let input2 = Input {
            tick: 2,
            buttons: 0,
            position: Some(pos2),
        };
        assert!(
            mgr.validate_input(1, &input2, 1.0),
            "10 units in 1 sec = 10 u/s should pass"
        );
    }
}
