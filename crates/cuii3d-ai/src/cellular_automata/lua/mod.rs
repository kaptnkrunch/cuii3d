//! Lua integration for CA rule hot-reloading via mlua.

/// Load CA rule overrides from Lua scripts at startup.
/// The scripts are embedded at compile time; hot-reload uses notify watcher.
pub fn load_ca_lua_rules() -> Result<(), String> {
    // CA Lua rules are loaded by cuii3d-scripting module at runtime.
    // This stub keeps the module present for future mlua wiring.
    Ok(())
}
