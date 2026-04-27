//! Lua state management with mlua

use mlua::prelude::LuaFunction;
use mlua::{Function, Lua, Result, Table};
use std::collections::HashMap;

/// Lua state manager with ECS bindings registered (CG18)
pub struct LuaState {
    lua: Lua,
    scripts: HashMap<String, String>,
}

impl LuaState {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();

        // CG18: Register ECS bindings as Lua globals
        Self::register_ecs_bindings(&lua)?;

        Ok(LuaState {
            lua,
            scripts: HashMap::new(),
        })
    }

    /// Register ECS helper functions into the Lua global table.
    ///
    /// Exposed API (callable from any Lua script):
    ///   cuii3d.log(msg)              — print to engine log
    ///   cuii3d.get_time()            — wall-clock seconds as f64
    ///   cuii3d.entity_valid(id)      — bool: entity handle not stale
    fn register_ecs_bindings(lua: &Lua) -> Result<()> {
        let cuii3d = lua.create_table()?;

        // log(msg): forward Lua print calls to the Rust log crate
        let log_fn: Function = lua.create_function(|_, msg: String| {
            log::info!("[Lua] {}", msg);
            Ok(())
        })?;
        cuii3d.set("log", log_fn)?;

        // get_time(): returns seconds since UNIX epoch as f64
        let time_fn: Function = lua.create_function(|_, ()| {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64();
            Ok(secs)
        })?;
        cuii3d.set("get_time", time_fn)?;

        // entity_valid(id): lightweight non-zero check
        // Full generation validation requires World access; pass entity id as u32.
        let valid_fn: Function = lua.create_function(|_, id: u32| {
            Ok(id != u32::MAX) // u32::MAX is the sentinel for "null entity"
        })?;
        cuii3d.set("entity_valid", valid_fn)?;

        // vec3(x, y, z): convenience constructor — returns a Lua table {x,y,z}
        let vec3_fn: Function = lua.create_function(|lua_ctx, (x, y, z): (f32, f32, f32)| {
            let t = lua_ctx.create_table()?;
            t.set("x", x)?;
            t.set("y", y)?;
            t.set("z", z)?;
            Ok(t)
        })?;
        cuii3d.set("vec3", vec3_fn)?;

        lua.globals().set("cuii3d", cuii3d)?;
        Ok(())
    }

    /// Load a script from a file (execute as statements; return value discarded)
    pub fn load_script(&mut self, path: &str) -> Result<()> {
        let code = std::fs::read_to_string(path)
            .map_err(|e| mlua::Error::RuntimeError(format!("Failed to read {}: {}", path, e)))?;
        self.lua.load(&code).exec()?;
        self.scripts.insert(path.to_string(), code);
        Ok(())
    }

    /// Evaluate a Lua expression/script and return its value. (CG20)
    ///
    /// Use this instead of `load_script` when the script `return`s a value —
    /// e.g. configuration tables, factory functions, or computed results.
    ///
    /// ```lua
    /// -- config.lua
    /// return { speed = 5.0, jump = 12.0 }
    /// ```
    pub fn eval_script<T: for<'lua> mlua::FromLua<'lua>>(&self, code: &str) -> Result<T> {
        self.lua.load(code).eval::<T>()
    }

    /// Load a script from a file and return its value. (CG20)
    pub fn load_script_with_return<T: for<'lua> mlua::FromLua<'lua>>(
        &mut self,
        path: &str,
    ) -> Result<T> {
        let code = std::fs::read_to_string(path)
            .map_err(|e| mlua::Error::RuntimeError(format!("Failed to read {}: {}", path, e)))?;
        let result = self.lua.load(&code).eval::<T>()?;
        self.scripts.insert(path.to_string(), code);
        Ok(result)
    }

    /// Execute a named function defined in a previously loaded script.
    /// Returns Ok(()) if the function doesn't exist (optional callbacks).
    pub fn call_fn(&self, name: &str) -> Result<()> {
        let globals = self.lua.globals();
        if let Ok(f) = globals.get::<_, LuaFunction<'_>>(name) {
            f.call::<(), ()>(())?;
        }
        Ok(())
    }

    /// Execute a named function with a single f32 argument (e.g. on_update(dt))
    pub fn call_fn_f32(&self, name: &str, arg: f32) -> Result<()> {
        let globals = self.lua.globals();
        if let Ok(f) = globals.get::<_, LuaFunction<'_>>(name) {
            f.call::<f32, ()>(arg)?;
        }
        Ok(())
    }

    /// Create a new isolated Lua table for an entity's script state
    pub fn create_entity_state(&self, _entity_id: u32) -> Result<Table<'_>> {
        self.lua.create_table()
    }

    /// Access the raw Lua context (for advanced binding from other crates)
    pub fn lua(&self) -> &Lua {
        &self.lua
    }
}

impl Default for LuaState {
    fn default() -> Self {
        Self::new().expect("Failed to create Lua state")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlua::prelude::LuaFunction;

    #[test]
    fn test_lua_state_creates_ok() {
        let state = LuaState::new();
        assert!(state.is_ok());
    }

    #[test]
    fn test_cuii3d_globals_registered() {
        let state = LuaState::new().unwrap();
        let globals = state.lua().globals();
        let re: Table = globals.get("cuii3d").unwrap();
        // log, get_time, entity_valid, vec3 should all be present
        assert!(re.get::<_, LuaFunction<'_>>("log").is_ok());
        assert!(re.get::<_, LuaFunction<'_>>("get_time").is_ok());
        assert!(re.get::<_, LuaFunction<'_>>("entity_valid").is_ok());
        assert!(re.get::<_, LuaFunction<'_>>("vec3").is_ok());
    }

    #[test]
    fn test_entity_valid_fn() {
        let state = LuaState::new().unwrap();
        let result: bool = state
            .lua()
            .load("return cuii3d.entity_valid(42)")
            .eval()
            .unwrap();
        assert!(result);

        let null_result: bool = state
            .lua()
            .load("return cuii3d.entity_valid(4294967295)")
            .eval()
            .unwrap();
        assert!(!null_result);
    }
}
