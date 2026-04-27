//! Lua Bindings — Unified registration for all cuii3d Lua APIs.
//!
//! ## API Structure
//! ```lua
//! cuii3d.log("hello")
//! cuii3d.get_time()
//! cuii3d.entity_valid(42)
//! cuii3d.vec3(1, 2, 3)
//!
//! cuii3d.ai.bt.execute(123, "patrol")
//! cuii3d.ai.path.find(start, goal)
//! cuii3d.ai.utility.evaluate({ "attack" = 0.8, "retreat" = 0.3 })
//! cuii3d.ai.flock.create_boid({ x=0, y=0, z=0 })
//!
//! cuii3d.world.foliage.create_cluster(10, 20, 0.5)
//! cuii3d.world.wind.get_direction(time)
//! cuii3d.world.biome.get_at(100, 200)
//! cuii3d.world.atmosphere.time_of_day(14.0)
//! cuii3d.world.wildlife.spawn("rabbit", 50, 30)
//!
//! cuii3d.game.spawn.entity({ x=0, y=0, z=0 })
//! cuii3d.game.spawn.npc("stormguard", 5)
//! cuii3d.game.weapons.damage("assault_rifle")
//! cuii3d.game.items.spawn("health_pack", 10, 0, 20)
//! cuii3d.game.abilities.activate(123, "dash")
//! cuii3d.game.chaos.trigger("meteor_strike")
//!
//! cuii3d.terrain.get_height(100, 200)
//! cuii3d.terrain.get_normal(100, 200)
//! cuii3d.terrain.raycast(origin, direction, 100)
//! cuii3d.terrain.get_material(100, 200)
//!
//! cuii3d.render.volumetric.fog_density(x, y, z, 0.5)
//! cuii3d.render.fluid.density(x, y, z, time)
//! cuii3d.render.post.bloom(1.5, 0.8)
//! cuii3d.render.color.exposure(0.5, 1.0)
//! ```

pub mod ai;
pub mod world;
pub mod game;
pub mod terrain;
pub mod render;

#[macro_export]
macro_rules! lua_table {
    ($ctx:expr => { $($k:expr => $v:expr),* $(,)? }) => {{
        let result: mlua::Table = $ctx.create_table()?;
        $(result.set($k, $v)?;)*
        result
    }};
}

use mlua::{Lua, Result, Table};
use std::sync::{Arc, RwLock};

pub type SharedWorld = Arc<RwLock<cuii3d_ecs::world::World>>;

pub fn register_all(lua: &Lua, world: SharedWorld) -> Result<()> {
    ai::AiBindings::register(lua, world)?;
    world::WorldBindings::register(lua)?;
    game::GameBindings::register(lua)?;
    terrain::TerrainBindings::register(lua)?;
    render::RenderBindings::register(lua)?;

    let globals = lua.globals();
    if let Ok(cuii3d) = globals.get::<_, Table>("cuii3d") {
        let info: Table = lua.create_table()?;
        info.set("version", "2.1.0")?;
        info.set("api_version", 3)?;
        let _ = cuii3d.set("info", info);
    }

    Ok(())
}

/// Facade kept for backward-compat with `lua::LuaBindings` call sites.
/// Delegates to the module-level `register_all` / `register_core` functions.
pub struct LuaBindings;

impl LuaBindings {
    pub fn new() -> Self {
        LuaBindings
    }

    /// Register the full engine Lua API (all sub-modules).
    pub fn register(lua: &Lua, world: SharedWorld) -> Result<()> {
        register_all(lua, world)
    }
}

impl Default for LuaBindings {
    fn default() -> Self {
        Self::new()
    }
}

pub fn register_core(lua: &Lua) -> Result<()> {
    let cuii3d = lua.create_table()?;

    let log_fn = lua.create_function(|_, msg: String| {
        log::info!("[Lua] {}", msg);
        Ok(())
    })?;
    cuii3d.set("log", log_fn)?;

    let time_fn = lua.create_function(|_, ()| {
        Ok(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64())
    })?;
    cuii3d.set("get_time", time_fn)?;

    let valid_fn = lua.create_function(|_, id: u32| Ok(id != u32::MAX))?;
    cuii3d.set("entity_valid", valid_fn)?;

    let vec3_fn = lua.create_function(|lua_ctx, (x, y, z): (f32, f32, f32)| {
        let t: Table = lua_ctx.create_table()?;
        t.set("x", x)?;
        t.set("y", y)?;
        t.set("z", z)?;
        Ok(t)
    })?;
    cuii3d.set("vec3", vec3_fn)?;

    let globals = lua.globals();
    globals.set("cuii3d", cuii3d)?;

    Ok(())
}
