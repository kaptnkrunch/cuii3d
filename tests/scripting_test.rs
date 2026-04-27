//! Phase 6 integration test — Scripting & Lua bindings.
//!
//! Verifies: ECS bindings round-trip, hot-reload detection,
//! math helpers, faction API, dt/time API, and entity lifecycle.

#[cfg(test)]
mod scripting_tests {
    use rustengine_core::ecs::component::Transform;
    use rustengine_core::ecs::world::World;
    use rustengine_scripting::lua::bindings::{LuaBindings, set_lua_dt};
    use rustengine_scripting::lua::hotreload::{HotReload, HotReloadConfig};
    use glam::Vec3;
    use mlua::Lua;
    use std::sync::{Arc, RwLock};

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn make_world() -> Arc<RwLock<World>> {
        Arc::new(RwLock::new(World::new()))
    }

    fn make_world_with_entity() -> (Arc<RwLock<World>>, u32) {
        let world = make_world();
        let entity = {
            let mut w = world.write().unwrap();
            let e = w.spawn();
            let mut t = Transform::new();
            t.position = Vec3::new(1.0, 2.0, 3.0);
            w.insert(e, t);
            e
        };
        (world, entity)
    }

    // ── Transform read/write ──────────────────────────────────────────────────

    #[test]
    fn lua_get_and_set_position() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world.clone()).unwrap();

        let script = format!(r#"
            local x, y, z = rustengine.get_position({e})
            assert(math.abs(x - 1.0) < 0.001, "x should be 1")
            assert(math.abs(y - 2.0) < 0.001, "y should be 2")
            assert(math.abs(z - 3.0) < 0.001, "z should be 3")

            rustengine.set_position({e}, 10.0, 20.0, 30.0)
        "#, e = entity);
        lua.load(&script).exec().expect("Lua position read/write must succeed");

        let w = world.read().unwrap();
        let t = w.get::<Transform>(entity).expect("transform must exist");
        assert!((t.position.x - 10.0).abs() < 0.001);
        assert!((t.position.y - 20.0).abs() < 0.001);
        assert!((t.position.z - 30.0).abs() < 0.001);
    }

    #[test]
    fn lua_set_position_affects_ecs() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world.clone()).unwrap();

        let script = format!(r#"
            rustengine.set_position({e}, -5.0, 0.0, 7.5)
        "#, e = entity);
        lua.load(&script).exec().unwrap();

        let w = world.read().unwrap();
        let t = w.get::<Transform>(entity).unwrap();
        assert!((t.position.x - (-5.0)).abs() < 0.001, "x must be -5");
        assert!((t.position.z - 7.5).abs() < 0.001, "z must be 7.5");
    }

    #[test]
    fn lua_get_scale_default_one() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        let script = format!(r#"
            local sx, sy, sz = rustengine.get_scale({e})
            assert(math.abs(sx - 1.0) < 0.001, "scale x should be 1")
        "#, e = entity);
        lua.load(&script).exec().expect("get_scale must work");
    }

    // ── Entity lifecycle ──────────────────────────────────────────────────────

    #[test]
    fn lua_entity_valid_for_existing_entity() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        let script = format!(r#"
            assert(rustengine.entity_valid({e}) == true, "entity must be valid")
            assert(rustengine.entity_valid(999999) == false, "phantom entity must be invalid")
        "#, e = entity);
        lua.load(&script).exec().expect("entity_valid check must work");
    }

    // ── Math helpers ─────────────────────────────────────────────────────────

    #[test]
    fn lua_vec3_length_and_normalize() {
        let lua = Lua::new();
        let (world, _) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        lua.load(r#"
            local v = rustengine.vec3(3.0, 4.0, 0.0)
            local len = rustengine.vec3_length(v)
            assert(math.abs(len - 5.0) < 0.001, "length must be 5")

            local n = rustengine.vec3_normalize(v)
            assert(math.abs(n.x - 0.6) < 0.001, "norm.x")
            assert(math.abs(n.y - 0.8) < 0.001, "norm.y")
        "#).exec().expect("vec3 math must work");
    }

    #[test]
    fn lua_vec3_cross_and_dot() {
        let lua = Lua::new();
        let (world, _) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        lua.load(r#"
            local a = rustengine.vec3(1,0,0)
            local b = rustengine.vec3(0,1,0)
            local c = rustengine.vec3_cross(a, b)
            assert(math.abs(c.z - 1.0) < 0.001, "cross product z")
            local d = rustengine.vec3_dot(a, b)
            assert(math.abs(d) < 0.001, "dot product of perpendicular")
        "#).exec().expect("cross/dot must work");
    }

    #[test]
    fn lua_lerp_and_clamp() {
        let lua = Lua::new();
        let (world, _) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        lua.load(r#"
            assert(math.abs(rustengine.lerp(0, 10, 0.5) - 5.0) < 0.001, "lerp 50%")
            assert(math.abs(rustengine.lerp(0, 10, 0.0) - 0.0) < 0.001, "lerp 0%")
            assert(math.abs(rustengine.lerp(0, 10, 1.0) - 10.0) < 0.001, "lerp 100%")
            assert(math.abs(rustengine.clamp(15, 0, 10) - 10.0) < 0.001, "clamp max")
            assert(math.abs(rustengine.clamp(-5, 0, 10) - 0.0) < 0.001, "clamp min")
        "#).exec().expect("lerp/clamp must work");
    }

    // ── Faction API ───────────────────────────────────────────────────────────

    #[test]
    fn lua_faction_names_and_colors() {
        let lua = Lua::new();
        let (world, _) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        lua.load(r#"
            local name0 = rustengine.faction_name(0)
            assert(type(name0) == "string" and #name0 > 0, "faction 0 must have a name")
            local col = rustengine.faction_color(0)
            assert(col.r ~= nil and col.g ~= nil and col.b ~= nil, "color must have r/g/b")
        "#).exec().expect("faction API must work");
    }

    // ── Delta-time ────────────────────────────────────────────────────────────

    #[test]
    fn lua_get_dt_returns_set_value() {
        let lua = Lua::new();
        let (world, _) = make_world_with_entity();
        LuaBindings::register(&lua, world).unwrap();

        set_lua_dt(0.016_667);
        lua.load(r#"
            local dt = rustengine.get_dt()
            assert(dt > 0.0, "dt must be positive")
            assert(dt < 1.0, "dt must be sub-second")
        "#).exec().expect("get_dt must work");
    }

    // ── Multi-statement script ────────────────────────────────────────────────

    #[test]
    fn lua_complex_script_move_entity() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world.clone()).unwrap();

        set_lua_dt(0.016);
        let script = format!(r#"
            local speed = 5.0
            local dt = rustengine.get_dt()
            local x, y, z = rustengine.get_position({e})
            rustengine.set_position({e}, x + speed * dt, y, z)
        "#, e = entity);
        lua.load(&script).exec().expect("complex script must execute");

        let w = world.read().unwrap();
        let t = w.get::<Transform>(entity).unwrap();
        // original x=1.0 + 5.0 * 0.016 = 1.08
        assert!(
            (t.position.x - 1.08).abs() < 0.01,
            "entity must have moved by speed*dt, got x={}",
            t.position.x
        );
    }

    // ── Hot-reload detection ──────────────────────────────────────────────────

    #[test]
    fn hotreload_detects_modified_file() {
        use std::io::Write;
        let dir     = std::env::temp_dir();
        let path    = dir.join(format!("test_script_{}.lua", std::process::id()));
        let path_str = path.to_str().unwrap();

        // Write initial file
        std::fs::write(&path, b"-- initial").unwrap();

        let mut hr = HotReload::new(HotReloadConfig {
            debounce_ms:       0,
            watch_directories: vec![dir.to_str().unwrap().to_string()],
        });
        hr.add_script(path_str);

        // Poll once — should have no changes
        let changed1 = hr.check_changes();
        assert!(changed1.is_empty(), "no changes immediately after registration");

        // Modify file (ensure mtime advances)
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(&path, b"-- modified").unwrap();

        // Give filesystem a moment
        std::thread::sleep(std::time::Duration::from_millis(20));
        let changed2 = hr.check_changes();
        assert!(
            changed2.contains(&path_str.to_string()),
            "modified script must appear in hot-reload changes"
        );

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn hotreload_no_false_positives() {
        let dir  = std::env::temp_dir();
        let path = dir.join(format!("no_change_{}.lua", std::process::id()));
        std::fs::write(&path, b"-- static").unwrap();

        let mut hr = HotReload::new(HotReloadConfig::default());
        hr.add_script(path.to_str().unwrap());

        // Poll immediately twice — no changes
        let c1 = hr.check_changes();
        let c2 = hr.check_changes();
        assert!(c1.is_empty(), "no changes on first poll");
        assert!(c2.is_empty(), "no changes on second poll without modification");

        std::fs::remove_file(&path).ok();
    }

    // ── Script executes 60 Hz without stutter ────────────────────────────────

    #[test]
    fn lua_script_60hz_performance() {
        let lua = Lua::new();
        let (world, entity) = make_world_with_entity();
        LuaBindings::register(&lua, world.clone()).unwrap();

        let script = format!(r#"
            local x, y, z = rustengine.get_position({e})
            rustengine.set_position({e}, x + 0.1, y, z)
        "#, e = entity);

        let t0 = std::time::Instant::now();
        for _ in 0..60 {
            set_lua_dt(0.016);
            lua.load(&script).exec().expect("script must not fail during 60 Hz loop");
        }
        let elapsed_ms = t0.elapsed().as_secs_f32() * 1000.0;
        println!("[scripting] 60 Hz Lua loop: {:.2}ms total", elapsed_ms);
        assert!(elapsed_ms < 200.0, "60 Lua frames must complete in < 200ms, took {}ms", elapsed_ms);
    }
}
