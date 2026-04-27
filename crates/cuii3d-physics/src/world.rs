//! Physics World - rapier3d integration

use cuii3d_ecs::component::Transform;
use cuii3d_ecs::entity::Entity;
use cuii3d_ecs::world::World;
use crate::ogc::{calculate_penetration_depth, OffsetVolume};
use rapier3d::prelude::*;
use std::collections::HashMap;
use cuii3d_common::DynamicsProvider;
use cuii3d_common::physics_types::ProviderType;

use crate::collider::ColliderShape;
use crate::dynamics::SolverRouter;
use crate::sync::{ColliderConfig, CollisionEvent};
use crate::traits::Stepper;

/// Physics world state
pub struct PhysicsWorld {
    rigid_body_set: RigidBodySet,
    collider_set: ColliderSet,
    impulse_joint_set: ImpulseJointSet,
    multibody_joint_set: MultibodyJointSet,
    physics_pipeline: PhysicsPipeline,
    island_manager: IslandManager,
    broad_phase: DefaultBroadPhase,
    narrow_phase: NarrowPhase,
    ccd_solver: CCDSolver,
    gravity: Vector<f32>,
    integration_parameters: IntegrationParameters,
    query_pipeline: QueryPipeline,
    ogc_volumes: HashMap<RigidBodyHandle, OffsetVolume>,
    solver_router: SolverRouter,
    tracked_bodies: Vec<RigidBodyHandle>,
    applied_controls: HashMap<RigidBodyHandle, (glam::Vec3, glam::Vec3)>,
}

impl PhysicsWorld {
    pub fn new(nerd_model_path: Option<&str>) -> Self {
        let mut world = PhysicsWorld {
            rigid_body_set: RigidBodySet::new(),
            collider_set: ColliderSet::new(),
            impulse_joint_set: ImpulseJointSet::new(),
            multibody_joint_set: MultibodyJointSet::new(),
            physics_pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            ccd_solver: CCDSolver::new(),
            gravity: vector![0.0, -9.81, 0.0],
            integration_parameters: IntegrationParameters::default(),
            query_pipeline: QueryPipeline::new(),
            ogc_volumes: HashMap::new(),
            solver_router: SolverRouter::new(),

            tracked_bodies: Vec::new(),
            applied_controls: HashMap::new(),
        };

        if let Some(path) = nerd_model_path {
            if let Err(e) = world.solver_router.load_neural_provider(path) {
                log::error!("Failed to load NeRD model from {}: {}", path, e);
            } else {
                log::info!("NeRD model loaded successfully from {}", path);
            }
        }

        world
    }

    pub fn with_gravity(mut self, gravity: Vector<f32>) -> Self {
        self.gravity = gravity;
        self
    }

    /// Mark a rigid body for telemetry tracking.
    pub fn track_body(&mut self, handle: RigidBodyHandle) {
        if !self.tracked_bodies.contains(&handle) {
            self.tracked_bodies.push(handle);
        }
    }

    pub fn add_rigid_body(&mut self, position: glam::Vec3, _mass: f32) -> RigidBodyHandle {
        let rigid_body = RigidBodyBuilder::dynamic()
            .translation(vector![position.x, position.y, position.z])
            .build();
        self.rigid_body_set.insert(rigid_body)
    }

    /// Assign an offset volume for OGC resolution to a rigid body
    pub fn add_ogc_volume(&mut self, handle: RigidBodyHandle, volume: OffsetVolume) {
        self.ogc_volumes.insert(handle, volume);
    }

    pub fn set_linvel(&mut self, handle: RigidBodyHandle, velocity: glam::Vec3) {
        if let Some(body) = self.rigid_body_set.get_mut(handle) {
            body.set_linvel(
                nalgebra::Vector3::new(velocity.x, velocity.y, velocity.z),
                true,
            );
        }
    }

    pub fn add_force(&mut self, handle: RigidBodyHandle, force: glam::Vec3) {
        if let Some(body) = self.rigid_body_set.get_mut(handle) {
            body.apply_impulse(nalgebra::Vector3::new(force.x, force.y, force.z), true);
            let entry = self
                .applied_controls
                .entry(handle)
                .or_insert((glam::Vec3::ZERO, glam::Vec3::ZERO));
            entry.0 += force;
        }
    }

    pub fn add_torque(&mut self, handle: RigidBodyHandle, torque: glam::Vec3) {
        if let Some(body) = self.rigid_body_set.get_mut(handle) {
            body.apply_torque_impulse(nalgebra::Vector3::new(torque.x, torque.y, torque.z), true);
            let entry = self
                .applied_controls
                .entry(handle)
                .or_insert((glam::Vec3::ZERO, glam::Vec3::ZERO));
            entry.1 += torque;
        }
    }

    pub fn set_provider_type(&mut self, handle: RigidBodyHandle, provider_type: ProviderType) {
        self.solver_router.set_provider_type(handle, provider_type);
    }
}

#[allow(unused_variables)]
impl DynamicsProvider for PhysicsWorld {
    fn get_velocity(&self, _entity: u64) -> [f32; 3] {
        todo!("Implement entity to rigid body mapping to retrieve velocity")
    }

    fn set_provider_type(&mut self, _handle: cuii3d_common::physics_types::RigidBodyHandle, _provider: ProviderType) {
        // TODO: Resolve u32 handle to rapier3d::prelude::RigidBodyHandle using a mapping
    }
}

impl Stepper for PhysicsWorld {
    fn step(&mut self, dt: f32) {
        self.step(dt);
    }
}

impl PhysicsWorld {
    /// Create a rigid body from ECS entity
    pub fn create_rigid_body(&mut self, _entity: Entity, transform: &Transform) -> RigidBodyHandle {
        let translation = nalgebra::Translation3::new(
             transform.position[0],
             transform.position[1],
             transform.position[2],

        );
        let rotation = nalgebra::UnitQuaternion::new_unchecked(nalgebra::Quaternion::new(
             transform.rotation[3],
             transform.rotation[0],
             transform.rotation[1],
             transform.rotation[2],

        ));
        let position = nalgebra::Isometry::from_parts(translation, rotation);

        let rigid_body = RigidBodyBuilder::dynamic().position(position).build();

        self.rigid_body_set.insert(rigid_body)
    }

    /// Create a static rigid body
    pub fn create_static_body(
        &mut self,
        _entity: Entity,
        transform: &Transform,
    ) -> RigidBodyHandle {
        let translation = nalgebra::Translation3::new(
             transform.position[0],
             transform.position[1],
             transform.position[2],

        );
        let rotation = nalgebra::UnitQuaternion::new_unchecked(nalgebra::Quaternion::new(
             transform.rotation[3],
             transform.rotation[0],
             transform.rotation[1],
             transform.rotation[2],

        ));
        let position = nalgebra::Isometry::from_parts(translation, rotation);

        let rigid_body = RigidBodyBuilder::fixed().position(position).build();

        self.rigid_body_set.insert(rigid_body)
    }

    /// Add a collider to a rigid body
    pub fn add_collider(&mut self, handle: RigidBodyHandle, collider: Collider) -> ColliderHandle {
        self.collider_set
            .insert_with_parent(collider, handle, &mut self.rigid_body_set)
    }

    /// Step the physics simulation
    pub fn step(&mut self, dt: f32) {
        self.integration_parameters.dt = dt;
        self.physics_pipeline.step(
            &self.gravity,
            &self.integration_parameters,
            &mut self.island_manager,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.rigid_body_set,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            &mut self.ccd_solver,
            None,
            &(),
            &(),
        );

        self.resolve_ogc_contacts();

        // Rebuild query pipeline so spatial queries reflect the new state.
        self.query_pipeline.update(&self.collider_set);
    }

    /// Update rigid body transform from ECS
    pub fn update_rigid_body_transform(&mut self, handle: RigidBodyHandle, transform: &Transform) {
        if let Some(body) = self.rigid_body_set.get_mut(handle) {
            let translation = nalgebra::Translation3::new(
                transform.position[0],
                transform.position[1],
                transform.position[2],
            );
            let rotation = nalgebra::UnitQuaternion::new_unchecked(nalgebra::Quaternion::new(
                transform.rotation[3],
                transform.rotation[0],
                transform.rotation[1],
                transform.rotation[2],
            ));
            let position = nalgebra::Isometry::from_parts(translation, rotation);
            body.set_position(position, true);
        }
    }

    /// Remove a rigid body
    pub fn remove_rigid_body(&mut self, handle: RigidBodyHandle) {
        self.rigid_body_set.remove(
            handle,
            &mut self.island_manager,
            &mut self.collider_set,
            &mut self.impulse_joint_set,
            &mut self.multibody_joint_set,
            true,
        );
    }

    /// Get rigid body position
    pub fn get_rigid_body_position(&self, handle: RigidBodyHandle) -> Option<glam::Vec3> {
        self.rigid_body_set.get(handle).map(|body| {
            let pos = body.translation();
            glam::Vec3::new(pos.x, pos.y, pos.z)
        })
    }

    /// Get rigid body rotation
    pub fn get_rigid_body_rotation(&self, handle: RigidBodyHandle) -> Option<glam::Quat> {
        self.rigid_body_set.get(handle).map(|body| {
            let rot = body.rotation();
            glam::Quat::from_xyzw(rot.i, rot.j, rot.k, rot.w)
        })
    }

    /// Get rigid body velocity
    pub fn get_rigid_body_velocity(&self, handle: RigidBodyHandle) -> Option<glam::Vec3> {
        self.rigid_body_set.get(handle).map(|body| {
            let vel = body.linvel();
            glam::Vec3::new(vel.x, vel.y, vel.z)
        })
    }

    /// Get rigid body angular velocity
    pub fn get_rigid_body_angular_velocity(&self, handle: RigidBodyHandle) -> Option<glam::Vec3> {
        self.rigid_body_set.get(handle).map(|body| {
            let vel = body.angvel();
            glam::Vec3::new(vel.x, vel.y, vel.z)
        })
    }

    /// Get rigid body handle for entity
    pub fn get_rigid_body(&self, handle: RigidBodyHandle) -> Option<&RigidBody> {
        self.rigid_body_set.get(handle)
    }

    fn resolve_ogc_contacts(&mut self) {
        let handles: Vec<RigidBodyHandle> = self.ogc_volumes.keys().cloned().collect();

        for handle in handles {
            let radius = self
                .ogc_volumes
                .get(&handle)
                .map(|v| v.radius)
                .unwrap_or(0.0);
            if radius <= 0.0 {
                continue;
            }

            let body_pos = match self.rigid_body_set.get(handle) {
                Some(b) => b.translation(),
                None => continue,
            };
            let point = nalgebra::Point3::from([body_pos.x, body_pos.y, body_pos.z]);

            let filter = QueryFilter::new().exclude_rigid_body(handle);

            if let Some(projection) = self.query_pipeline.project_point(
                &self.rigid_body_set,
                &self.collider_set,
                &point,
                true,
                filter,
            ) {
                let surface_point = projection.1.point;
                let normal_vec = point - surface_point;
                let normal = if normal_vec.norm() > 1e-6 {
                    normal_vec.normalize()
                } else {
                    nalgebra::Vector3::y()
                };

                let depth = calculate_penetration_depth(
                    glam::Vec3::new(point.x, point.y, point.z),
                    glam::Vec3::new(surface_point.x, surface_point.y, surface_point.z),
                    glam::Vec3::new(normal.x, normal.y, normal.z),
                    radius,
                );

                if depth > 0.0 {
                    let correction_vec =
                        nalgebra::Vector3::new(normal.x, normal.y, normal.z) * depth;

                    if let Some(body) = self.rigid_body_set.get_mut(handle) {
                        let mut pos = *body.position();
                        pos.translation.vector += correction_vec;
                        body.set_position(pos, true);

                        let vel = *body.linvel();
                        let normal_nalgebra = nalgebra::Vector3::new(normal.x, normal.y, normal.z);
                        let vel_dot_n = vel.dot(&normal_nalgebra);

                        if vel_dot_n < 0.0 {
                            body.set_linvel(vel - (vel_dot_n * normal_nalgebra), true);
                        }
                    }

                    // Rust guideline compliant 2026-02-21
                }
            }
        }
    }

    /// Sync physics state back to ECS using entity mapping
    ///
    /// Iterates all rigid bodies, reads their position/rotation/velocity,
    /// and writes back to the corresponding ECS entity's Transform and Velocity components.
    pub fn sync_to_ecs(
        &mut self,
        world: &mut World,
        body_to_entity: &HashMap<RigidBodyHandle, Entity>,
    ) {
        for (handle, entity) in body_to_entity {
            if let Some(body) = self.rigid_body_set.get(*handle) {
                let position = body.translation();
                let rotation = body.rotation();

                if let Some(transform) = world.get_mut::<Transform>(*entity) {
                     transform.position = glam::Vec3::new(position.x, position.y, position.z).into();
                     transform.rotation = glam::Quat::from_xyzw(rotation.i, rotation.j, rotation.k, rotation.w).into();
                }

                if let Some(velocity) =
                    world.get_mut::<cuii3d_common::shared::types::Velocity>(*entity)
                {
                    let linvel = body.linvel();
                    velocity.linear = (*linvel).into();
                    let angvel = body.angvel();
                    velocity.angular = (*angvel).into();
                }
            }
        }
    }

    /// Get gravity
    pub fn gravity(&self) -> Vector<f32> {
        self.gravity
    }

    /// Set gravity
    pub fn set_gravity(&mut self, gravity: Vector<f32>) {
        self.gravity = gravity;
    }

    /// Create a collider from config
    pub fn create_collider_from_config(
        &mut self,
        body_handle: RigidBodyHandle,
        config: &ColliderConfig,
    ) -> ColliderHandle {
        let builder = match &config.shape {
            ColliderShape::Ball { radius } => ColliderBuilder::ball(*radius),
            ColliderShape::Cuboid { half_extents } => {
                ColliderBuilder::cuboid(half_extents.x, half_extents.y, half_extents.z)
            }
            ColliderShape::Capsule {
                half_height,
                radius,
            } => ColliderBuilder::capsule_x(*half_height, *radius),
            ColliderShape::Cylinder {
                half_height,
                radius,
            } => ColliderBuilder::cylinder(*half_height, *radius),
            ColliderShape::Cone {
                half_height,
                radius,
            } => ColliderBuilder::cone(*half_height, *radius),
            ColliderShape::ConvexHull { points } => {
                let rapier_pts: Vec<nalgebra::Point3<f32>> = points
                    .iter()
                    .map(|p| nalgebra::Point3::new(p.x, p.y, p.z))
                    .collect();
                ColliderBuilder::convex_hull(&rapier_pts)
                    .unwrap_or_else(|| {
                        log::error!("ConvexHull: could not build convex hull");
                        ColliderBuilder::ball(0.1)
                    })
            }
            ColliderShape::Trimesh { vertices, indices } => {
                let rapier_verts: Vec<nalgebra::Point3<f32>> = vertices
                    .iter()
                    .map(|v| nalgebra::Point3::new(v.x, v.y, v.z))
                    .collect();
                ColliderBuilder::trimesh(rapier_verts, indices.clone())
            }
            ColliderShape::Heightfield {
                heights,
                rows,
                cols,
                scale,
            } => {
                let matrix = nalgebra::DMatrix::from_fn(*rows, *cols, |r, c| heights[r * cols + c]);
                ColliderBuilder::heightfield(
                    matrix,
                    nalgebra::Vector3::new(scale.x, scale.y, scale.z),
                )
            }
        };

        let collider = builder
            .friction(config.friction)
            .restitution(config.restitution)
            .sensor(config.sensor)
            .build();

        self.collider_set
            .insert_with_parent(collider, body_handle, &mut self.rigid_body_set)
    }

    /// Remove a collider
    pub fn remove_collider(&mut self, handle: ColliderHandle) {
        self.collider_set.remove(
            handle,
            &mut self.island_manager,
            &mut self.rigid_body_set,
            true,
        );
    }

    /// Collect collision events from narrow phase
    pub fn collect_collision_events(
        &self,
        collider_to_entity: &HashMap<ColliderHandle, Entity>,
        events: &mut Vec<CollisionEvent>,
    ) {
        for contact_pair in self.narrow_phase.contact_pairs() {
            let entity_a = match collider_to_entity.get(&contact_pair.collider1) {
                Some(e) => *e,
                None => continue,
            };
            let entity_b = match collider_to_entity.get(&contact_pair.collider2) {
                Some(e) => *e,
                None => continue,
            };

            if contact_pair.has_any_active_contact {
                events.push(CollisionEvent {
                    entity_a,
                    entity_b,
                    started: true,
                });
            }
        }

        for (c1, c2, intersecting) in self.narrow_phase.intersection_pairs() {
            let entity_a = match collider_to_entity.get(&c1) {
                Some(e) => *e,
                None => continue,
            };
            let entity_b = match collider_to_entity.get(&c2) {
                Some(e) => *e,
                None => continue,
            };

            events.push(CollisionEvent {
                entity_a,
                entity_b,
                started: intersecting,
            });
        }
    }
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new(None)
    }
}

impl PhysicsWorld {
    // ── Spatial query integration ─────────────────────────────────────────────────

    /// Rebuild the internal `QueryPipeline` from the current collider set.
    /// Call after any collider insertion/removal before issuing spatial queries.
    pub fn rebuild_query_pipeline(&mut self) {
        self.query_pipeline.update(&self.collider_set);
    }

    /// Cast a single ray and return the closest hit.
    pub fn raycast(
        &self,
        origin: glam::Vec3,
        direction: glam::Vec3,
        max_toi: f32,
        solid: bool,
        collider_map: &std::collections::HashMap<ColliderHandle, cuii3d_ecs::entity::Entity>,
    ) -> Option<crate::queries::RayHit> {
        use crate::queries::PhysicsQueries;
        let pq = PhysicsQueries {
            pipeline: self.query_pipeline.clone(),
        };
        pq.raycast(
            &self.collider_set,
            &self.rigid_body_set,
            origin,
            direction,
            max_toi,
            solid,
            QueryFilter::default(),
            collider_map,
        )
    }

    /// Sphere overlap query.
    pub fn overlap_sphere(
        &self,
        center: glam::Vec3,
        radius: f32,
        collider_map: &std::collections::HashMap<ColliderHandle, cuii3d_ecs::entity::Entity>,
    ) -> Option<crate::queries::OverlapHit> {
        use crate::queries::PhysicsQueries;
        let pq = PhysicsQueries {
            pipeline: self.query_pipeline.clone(),
        };
        pq.overlap_sphere(
            &self.collider_set,
            &self.rigid_body_set,
            center,
            radius,
            QueryFilter::default(),
            collider_map,
        )
    }
}
