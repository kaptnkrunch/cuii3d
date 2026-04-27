//! ECS ↔ Physics synchronization

use crate::world::PhysicsWorld;
use cuii3d_ecs::component::Transform;
use cuii3d_common::shared::types::Velocity;
use cuii3d_ecs::entity::Entity;
use cuii3d_ecs::world::World;
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle, RigidBodyType};
use std::collections::HashMap;

use crate::collider::ColliderShape;

/// Physics body type for ECS entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BodyType {
    #[default]
    Dynamic,
    Static,
    KinematicPosition,
    KinematicVelocity,
}

impl From<BodyType> for RigidBodyType {
    fn from(t: BodyType) -> Self {
        match t {
            BodyType::Dynamic => RigidBodyType::Dynamic,
            BodyType::Static => RigidBodyType::Fixed,
            BodyType::KinematicPosition => RigidBodyType::KinematicPositionBased,
            BodyType::KinematicVelocity => RigidBodyType::KinematicVelocityBased,
        }
    }
}

/// Collider configuration for ECS entities
#[derive(Debug, Clone)]
pub struct ColliderConfig {
    pub shape: ColliderShape,
    pub friction: f32,
    pub restitution: f32,
    pub sensor: bool,
}

impl Default for ColliderConfig {
    fn default() -> Self {
        ColliderConfig {
            shape: ColliderShape::Cuboid {
                half_extents: glam::Vec3::new(0.5, 0.5, 0.5),
            },
            friction: 0.5,
            restitution: 0.3,
            sensor: false,
        }
    }
}

/// Maps ECS entities to physics handles
#[derive(Default)]
pub struct EntityPhysicsMap {
    entity_to_body: HashMap<Entity, RigidBodyHandle>,
    body_to_entity: HashMap<RigidBodyHandle, Entity>,
    entity_to_collider: HashMap<Entity, ColliderHandle>,
    collider_to_entity: HashMap<ColliderHandle, Entity>,
}

/// Collision event reported back to ECS
#[derive(Debug, Clone)]
pub struct CollisionEvent {
    pub entity_a: Entity,
    pub entity_b: Entity,
    pub started: bool,
}

/// Sync between ECS and physics world
pub struct PhysicsSync {
    entity_map: EntityPhysicsMap,
    body_types: HashMap<Entity, BodyType>,
    collider_configs: HashMap<Entity, ColliderConfig>,
}

impl PhysicsSync {
    pub fn new() -> Self {
        PhysicsSync {
            entity_map: EntityPhysicsMap::default(),
            body_types: HashMap::new(),
            collider_configs: HashMap::new(),
        }
    }

    /// Create physics body for entity with specified body type
    pub fn create_body(
        &mut self,
        physics: &mut PhysicsWorld,
        entity: Entity,
        world: &World,
        body_type: BodyType,
    ) {
        if let Some(transform) = world.get::<Transform>(entity) {
            let handle = match body_type {
                BodyType::Static => physics.create_static_body(entity, transform),
                _ => physics.create_rigid_body(entity, transform),
            };
            self.entity_map.entity_to_body.insert(entity, handle);
            self.entity_map.body_to_entity.insert(handle, entity);
            self.body_types.insert(entity, body_type);

            if let Some(config) = self.collider_configs.get(&entity) {
                let collider = physics.create_collider_from_config(handle, config);
                self.entity_map.entity_to_collider.insert(entity, collider);
                self.entity_map.collider_to_entity.insert(collider, entity);
            }
        }
    }

    /// Create physics body with default dynamic type
    pub fn create_body_default(
        &mut self,
        physics: &mut PhysicsWorld,
        entity: Entity,
        world: &World,
    ) {
        self.create_body(physics, entity, world, BodyType::Dynamic);
    }

    /// Set collider config for an entity (applied on next body creation or update)
    pub fn set_collider_config(&mut self, entity: Entity, config: ColliderConfig) {
        self.collider_configs.insert(entity, config);
    }

    /// Update existing collider for entity with current config
    pub fn update_collider(&mut self, physics: &mut PhysicsWorld, entity: Entity) {
        if let Some(config) = self.collider_configs.get(&entity).cloned() {
            if let Some(body_handle) = self.entity_map.entity_to_body.get(&entity).copied() {
                if let Some(old_collider) = self.entity_map.entity_to_collider.get(&entity).copied()
                {
                    physics.remove_collider(old_collider);
                }
                let collider = physics.create_collider_from_config(body_handle, &config);
                self.entity_map.entity_to_collider.insert(entity, collider);
                self.entity_map.collider_to_entity.insert(collider, entity);
            }
        }
    }

    /// Remove physics body and collider for entity
    pub fn remove_body(&mut self, physics: &mut PhysicsWorld, entity: Entity) {
        if let Some(handle) = self.entity_map.entity_to_body.remove(&entity) {
            if let Some(collider_handle) = self.entity_map.entity_to_collider.remove(&entity) {
                physics.remove_collider(collider_handle);
                self.entity_map.collider_to_entity.remove(&collider_handle);
            }
            physics.remove_rigid_body(handle);
            self.entity_map.body_to_entity.remove(&handle);
            self.body_types.remove(&entity);
            self.collider_configs.remove(&entity);
        }
    }

    /// Sync ECS transforms to physics (only dirty transforms)
    pub fn sync_ecs_to_physics(&mut self, physics: &mut PhysicsWorld, world: &World) {
        for (entity, handle) in &self.entity_map.entity_to_body {
            if let Some(transform) = world.get::<Transform>(*entity) {
                if let (Some(pos), Some(rot)) = (physics.get_rigid_body_position(*handle), physics.get_rigid_body_rotation(*handle)) {
                    let pos_arr: [f32; 3] = pos.into();
                    let rot_arr: [f32; 4] = rot.into();
                    if transform.position != pos_arr || transform.rotation != rot_arr {
                        physics.update_rigid_body_transform(*handle, transform);
                    }
                }
            }
        }
    }

    /// Sync physics transforms and velocity to ECS
    pub fn sync_physics_to_ecs(&mut self, physics: &PhysicsWorld, world: &mut World) {
        for (handle, entity) in &self.entity_map.body_to_entity {
            if let Some(pos) = physics.get_rigid_body_position(*handle) {
                if let Some(rot) = physics.get_rigid_body_rotation(*handle) {
                    if let Some(transform) = world.get_mut::<Transform>(*entity) {
                         transform.position = pos.into();
                         transform.rotation = rot.into();

                    }
                }
            }

            if let Some(vel) = physics.get_rigid_body_velocity(*handle) {
                if let Some(velocity) = world.get_mut::<Velocity>(*entity) {
                    velocity.linear = vel.into();
                }
            }

            if let Some(ang_vel) = physics.get_rigid_body_angular_velocity(*handle) {
                if let Some(velocity) = world.get_mut::<Velocity>(*entity) {
                    velocity.angular = ang_vel.into();
                }
            }
        }
    }

    /// Get collider handle for entity
    pub fn get_collider_handle(&self, entity: Entity) -> Option<ColliderHandle> {
        self.entity_map.entity_to_collider.get(&entity).copied()
    }

    /// Get entity count in physics sync
    pub fn entity_count(&self) -> usize {
        self.entity_map.entity_to_body.len()
    }

    /// Get body type for entity
    pub fn get_body_type(&self, entity: Entity) -> Option<BodyType> {
        self.body_types.get(&entity).copied()
    }

    /// Check if entity has physics body
    pub fn has_body(&self, entity: Entity) -> bool {
        self.entity_map.entity_to_body.contains_key(&entity)
    }

    /// Check if entity has collider
    pub fn has_collider(&self, entity: Entity) -> bool {
        self.entity_map.entity_to_collider.contains_key(&entity)
    }

    /// Build a collider → entity lookup map for spatial queries (raycast, overlap).
    pub fn build_collider_entity_map(&self) -> HashMap<rapier3d::prelude::ColliderHandle, Entity> {
        self.entity_map.collider_to_entity.clone()
    }
}

impl Default for PhysicsSync {
    fn default() -> Self {
        Self::new()
    }
}
