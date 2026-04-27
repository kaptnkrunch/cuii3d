//! Lua submodule — mlua 0.9 (Lua 5.4) scripting with hot reload.

pub mod bindings;
pub mod hotreload;
pub mod modding;
pub mod state;

pub use bindings::{
    LuaBindings, register_all, register_core, SharedWorld,
    ai::AiBindings, world::WorldBindings, game::GameBindings, terrain::TerrainBindings,
    render::RenderBindings,
};
pub use hotreload::HotReload;
pub use modding::LuaModdingLayer;
pub use state::LuaState;
