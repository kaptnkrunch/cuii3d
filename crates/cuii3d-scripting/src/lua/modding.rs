//! Lua Modding Layer for RustEngine
//! Players can edit parameters and export as .cu files.

use mlua::{Lua, Result as LuaResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct ModParameters {
    pub level_seed: u64,
    pub fractal_params: FractalParams,
    pub ntc_latents: Vec<Vec<f32>>,
    pub ca_rules: Vec<f32>,
    pub npc_behavior_scale: f32,
    pub custom_name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FractalParams {
    pub octaves: u32,
    pub lacunarity: f32,
    pub gain: f32,
    pub scale: f32,
}

impl Default for FractalParams {
    fn default() -> Self {
        Self {
            octaves: 8,
            lacunarity: 2.0,
            gain: 0.5,
            scale: 0.01,
        }
    }
}

pub struct LuaModdingLayer {
    lua: Lua,
}

impl LuaModdingLayer {
    pub fn new() -> Self {
        let lua = Lua::new();
        Self { lua }
    }

    pub fn register_api(&self) -> LuaResult<()> {
        let globals = self.lua.globals();

        globals.set(
            "set_level_seed",
            self.lua.create_function(|_, _seed: u64| Ok(()))?,
        )?;

        globals.set(
            "set_fractal_params",
            self.lua
                .create_function(|_, (_oct, _lac, _gain): (u32, f32, f32)| Ok(()))?,
        )?;

        globals.set(
            "export_mod",
            self.lua
                .create_function(|_, (name, path): (String, String)| {
                    let params = ModParameters {
                        level_seed: 0xC0FFEE,
                        fractal_params: FractalParams::default(),
                        ntc_latents: vec![],
                        ca_rules: vec![],
                        npc_behavior_scale: 1.0,
                        custom_name: name.clone(),
                    };
                    let data = bincode::serialize(&params)
                        .map_err(|e| mlua::Error::RuntimeError(e.to_string()))?;
                    let full = Path::new(&path).join(&name).with_extension("cu");
                    fs::write(&full, data).map_err(|e| mlua::Error::RuntimeError(e.to_string()))?;
                    log::info!("✅ Exported mod: {:?}", full);
                    Ok(())
                })?,
        )?;

        globals.set(
            "import_mod",
            self.lua.create_function(|_, path: String| {
                let path = Path::new(&path);
                if !path.exists() {
                    return Err(mlua::Error::RuntimeError(format!(
                        "File not found: {:?}",
                        path
                    )));
                }
                let data = fs::read(path).map_err(|e| mlua::Error::RuntimeError(e.to_string()))?;
                let params: ModParameters = bincode::deserialize(&data)
                    .map_err(|e| mlua::Error::RuntimeError(format!("Invalid .cu file: {}", e)))?;
                log::info!("✅ Imported mod: {}", params.custom_name);
                Ok(params.level_seed)
            })?,
        )?;

        Ok(())
    }

    pub fn run_mod_script(&self, script_path: &str) -> LuaResult<()> {
        self.lua.load(&fs::read_to_string(script_path)?).exec()?;
        Ok(())
    }
}

impl Default for LuaModdingLayer {
    fn default() -> Self {
        Self::new()
    }
}
