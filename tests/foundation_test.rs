//! Phase 1 foundation integration tests.
//! Verifies: ECS allocation, logging, platform detection, math utilities.

#[cfg(test)]
mod foundation {
    use rustengine_core::ecs::world::World;
    use rustengine_core::ecs::component::Transform;
    use rustengine_core::platform::{Platform, PlatformCapabilities, DisplayTier};
    use rustengine_core::log::LOG_LEVEL;
    use glam::Vec3;

    // ── ECS allocation ────────────────────────────────────────────────────────

    #[test]
    fn ecs_spawn_and_insert() {
        let mut world = World::new();
        let e = world.spawn();
        let mut t = Transform::new();
        t.position = Vec3::new(1.0, 2.0, 3.0);
        world.insert(e, t);
        let retrieved = world.get::<Transform>(e).expect("transform missing");
        assert_eq!(retrieved.position, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn ecs_entity_count() {
        let mut world = World::new();
        assert_eq!(world.entity_count(), 0);
        for _ in 0..10 { world.spawn(); }
        assert_eq!(world.entity_count(), 10);
    }

    #[test]
    fn ecs_generational_handle_invalidation() {
        let mut world = World::new();
        let e = world.spawn();
        world.insert(e, Transform::new());
        assert!(world.get::<Transform>(e).is_some());
        world.despawn(e);
        // After despawn, old handle must not resolve
        assert!(world.get::<Transform>(e).is_none());
    }

    // ── Platform detection ────────────────────────────────────────────────────

    #[test]
    fn platform_detect() {
        let p = Platform::current();
        // Must be one of the known platforms
        assert!(matches!(p,
            Platform::Windows | Platform::Linux | Platform::MacOS | Platform::Unknown
        ));
    }

    #[test]
    fn display_tier_high() {
        let t = DisplayTier::detect(1920, 1080, 144);
        assert_eq!(t, DisplayTier::High);
    }

    #[test]
    fn display_tier_medium() {
        let t = DisplayTier::detect(1920, 1080, 60);
        assert_eq!(t, DisplayTier::Medium);
    }

    #[test]
    fn capabilities_cpu_threads() {
        let caps = PlatformCapabilities::detect(1920, 1080, 144);
        assert!(caps.cpu_threads >= 1);
    }

    // ── Logging ───────────────────────────────────────────────────────────────

    #[test]
    fn log_level_compile_time() {
        // LOG_LEVEL must be a valid log::Level (won't compile otherwise)
        let _ = LOG_LEVEL;
    }

    // ── Math utilities ────────────────────────────────────────────────────────

    #[test]
    fn quantize_position_roundtrip() {
        use rustengine_core::math::quantize::QuantizedPosition;
        let original = Vec3::new(12.5, -3.75, 100.0);
        let q   = QuantizedPosition::from_vec3(original);
        let out = q.to_vec3();
        // Within quantization error (fixed-point 1/100 m precision)
        assert!((out.x - original.x).abs() < 0.02, "x precision");
        assert!((out.y - original.y).abs() < 0.02, "y precision");
        assert!((out.z - original.z).abs() < 0.02, "z precision");
    }
}
