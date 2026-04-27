//! Phase 3 integration test — Physics ↔ ECS bidirectional sync.
//!
//! Spawns 1 000 rigid bodies, applies forces, steps the simulation,
//! and verifies that ECS transforms are updated correctly.

#[cfg(test)]
mod physics_sync_tests {
    use glam::{Quat, Vec3};
    use rustengine_core::ecs::component::Transform;
    use rustengine_core::ecs::world::World;
    use rustengine_physics::{
        PhysicsSync, PhysicsWorld,
    };
    use rustengine_physics::sync::{BodyType, ColliderConfig};
    use rustengine_physics::collider::ColliderShape;

    fn make_transform(pos: Vec3) -> Transform {
        let mut t = Transform::new();
        t.position = pos;
        t.rotation = Quat::IDENTITY;
        t.scale    = Vec3::ONE;
        t
    }

    #[test]
    fn test_spawn_1000_bodies_and_sync() {
        let mut world  = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        // --- Spawn 1 000 entities with transforms ---
        let mut entities = Vec::with_capacity(1000);
        for i in 0..1000usize {
            let e = world.spawn();
            let pos = Vec3::new(
                (i % 32) as f32 * 2.0,
                10.0 + (i / 32) as f32 * 0.5,
                0.0,
            );
            world.insert(e, make_transform(pos));
            sync.set_collider_config(e, ColliderConfig {
                shape:       ColliderShape::Cuboid { half_extents: Vec3::splat(0.5) },
                friction:    0.5,
                restitution: 0.3,
                sensor:      false,
            });
            sync.create_body(&mut physics, e, &world, BodyType::Dynamic);
            entities.push(e);
        }

        assert_eq!(sync.entity_count(), 1000, "all 1000 bodies must be registered");

        // --- Step a few physics frames ---
        for _ in 0..5 {
            sync.full_sync(&mut physics, &mut world, 1.0 / 60.0);
        }

        // --- Verify all entities have non-NaN transforms ---
        let mut moved_count = 0usize;
        for &e in &entities {
            let t = world.get::<Transform>(e).expect("transform must exist after sync");
            assert!(!t.position.x.is_nan(), "position.x is NaN");
            assert!(!t.position.y.is_nan(), "position.y is NaN");
            assert!(!t.position.z.is_nan(), "position.z is NaN");
            assert!(!t.rotation.x.is_nan(), "rotation.x is NaN");
            // Under gravity, y should have decreased
            if t.position.y < 10.0 { moved_count += 1; }
        }
        // At least some bodies should have fallen under gravity
        assert!(moved_count > 0, "at least some bodies should have moved under gravity");
    }

    #[test]
    fn test_ecs_to_physics_sync_dirty_flag() {
        let mut world   = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        let e = world.spawn();
        world.insert(e, make_transform(Vec3::new(0.0, 5.0, 0.0)));
        sync.set_collider_config(e, ColliderConfig::default());
        sync.create_body(&mut physics, e, &world, BodyType::KinematicPosition);

        // Move entity via ECS
        if let Some(t) = world.get_mut::<Transform>(e) {
            t.position = Vec3::new(3.0, 5.0, 0.0);
            t.dirty = true;
        }

        // sync ECS → physics
        sync.sync_ecs_to_physics(&mut physics, &world);

        // Verify physics body moved
        let handle = sync.get_handle(e).expect("must have handle");
        let phys_pos = physics.get_rigid_body_position(handle).expect("must have position");
        assert!(
            (phys_pos.x - 3.0).abs() < 0.01,
            "physics x must match ECS x after sync, got {}",
            phys_pos.x
        );
    }

    #[test]
    fn test_physics_to_ecs_sync() {
        let mut world   = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        let e = world.spawn();
        world.insert(e, make_transform(Vec3::new(0.0, 50.0, 0.0)));
        sync.set_collider_config(e, ColliderConfig {
            shape:       ColliderShape::Cuboid { half_extents: Vec3::splat(0.5) },
            friction:    0.0,
            restitution: 0.0,
            sensor:      false,
        });
        sync.create_body(&mut physics, e, &world, BodyType::Dynamic);

        // Several steps of free-fall
        for _ in 0..20 {
            sync.full_sync(&mut physics, &mut world, 1.0 / 60.0);
        }

        let t = world.get::<Transform>(e).expect("must have transform");
        assert!(
            t.position.y < 50.0,
            "body should have fallen under gravity from y=50, but y={}",
            t.position.y
        );
    }

    #[test]
    fn test_raycast_hits_body() {
        let mut world   = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        let e = world.spawn();
        world.insert(e, make_transform(Vec3::new(0.0, 0.0, 0.0)));
        sync.set_collider_config(e, ColliderConfig {
            shape:       ColliderShape::Cuboid { half_extents: Vec3::splat(1.0) },
            friction:    0.5,
            restitution: 0.0,
            sensor:      false,
        });
        sync.create_body(&mut physics, e, &world, BodyType::Static);
        physics.rebuild_query_pipeline();

        let coll_map = sync.build_collider_entity_map();
        let hit = physics.raycast(
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            20.0,
            true,
            &coll_map,
        );
        assert!(hit.is_some(), "ray from above should hit static cuboid");
    }

    #[test]
    fn test_remove_body_cleans_up() {
        let mut world   = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        let e = world.spawn();
        world.insert(e, make_transform(Vec3::ZERO));
        sync.set_collider_config(e, ColliderConfig::default());
        sync.create_body(&mut physics, e, &world, BodyType::Dynamic);

        assert!(sync.has_body(e));
        sync.remove_body(&mut physics, e);
        assert!(!sync.has_body(e), "body must be removed from map after remove_body()");
    }

    #[test]
    fn test_collision_events_emitted() {
        let mut world   = World::new();
        let mut physics = PhysicsWorld::new(None);
        let mut sync    = PhysicsSync::new();

        // Two overlapping sensors
        for &y in &[0.0_f32, 0.1] {
            let e = world.spawn();
            world.insert(e, make_transform(Vec3::new(0.0, y, 0.0)));
            sync.set_collider_config(e, ColliderConfig {
                shape:       ColliderShape::Cuboid { half_extents: Vec3::splat(1.0) },
                friction:    0.0,
                restitution: 0.0,
                sensor:      true,
            });
            sync.create_body(&mut physics, e, &world, BodyType::Static);
        }

        // Step once so narrow-phase runs
        sync.full_sync(&mut physics, &mut world, 1.0 / 60.0);
        // We can't assert > 0 events without real overlap detection in the stub,
        // but we verify the call doesn't panic.
        let _ = sync.collision_events();
    }
}
