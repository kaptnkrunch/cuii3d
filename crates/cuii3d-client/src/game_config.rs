//! Simplified Game Configuration Loader
//!
//! // Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleKey {
    Backquote,
    Tab,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Semicolon,
}

impl Default for ConsoleKey {
    fn default() -> Self {
        Self::Backquote
    }
}

impl ConsoleKey {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "backquote" | "grave" => Self::Backquote,
            "tab" => Self::Tab,
            "f1" => Self::F1,
            "f2" => Self::F2,
            "f3" => Self::F3,
            "f4" => Self::F4,
            "f5" => Self::F5,
            "f6" => Self::F6,
            "f7" => Self::F7,
            "f8" => Self::F8,
            "f9" => Self::F9,
            "f10" => Self::F10,
            "f11" => Self::F11,
            "f12" => Self::F12,
            "semicolon" => Self::Semicolon,
            _ => Self::Backquote,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameConfig {
    sections: HashMap<String, HashMap<String, String>>,
}

impl Default for GameConfig {
    fn default() -> Self {
        let mut sections = HashMap::new();

        let mut dev = HashMap::new();
        dev.insert("nerd_console".into(), "off".into());
        dev.insert("console_toggle_key".into(), "Backquote".into());
        dev.insert("wireframe".into(), "off".into());
        dev.insert("physics_debug".into(), "off".into());
        dev.insert("show_fps".into(), "off".into());
        dev.insert("show_profiler".into(), "off".into());
        dev.insert("entity_labels".into(), "off".into());
        dev.insert("cheats".into(), "off".into());

        let mut gameplay = HashMap::new();
        gameplay.insert("timescale".into(), "1.0".into());
        gameplay.insert("spawnmultiplier".into(), "1.0".into());
        gameplay.insert("healthmultiplier".into(), "1.0".into());
        gameplay.insert("damagemultiplier".into(), "1.0".into());
        gameplay.insert("xpmultiplier".into(), "1.0".into());
        gameplay.insert("infinite_ammo".into(), "off".into());
        gameplay.insert("instant_respawn".into(), "off".into());
        gameplay.insert("no_friendly_fire".into(), "off".into());

        let mut network = HashMap::new();
        network.insert("network_mode".into(), "manual".into());
        network.insert("simulate_latency".into(), "0".into());
        network.insert("simulate_packet_loss".into(), "0".into());
        network.insert("show_lag_comp".into(), "off".into());
        network.insert("network_rate".into(), "20".into());

        let mut render = HashMap::new();
        render.insert("render_tier".into(), "0".into());
        render.insert("resolution_scale".into(), "100".into());
        render.insert("vsync".into(), "on".into());
        render.insert("draw_distance".into(), "500.0".into());
        render.insert("shadows".into(), "on".into());
        render.insert("shadow_resolution".into(), "1024".into());
        render.insert("post_processing".into(), "on".into());
        render.insert("debug_overlay".into(), "off".into());
        render.insert("deform_budget_ms".into(), "1.0".into());
        render.insert("max_deform_primitives".into(), "32".into());

        let mut physics = HashMap::new();
        physics.insert("timescale".into(), "1.0".into());
        physics.insert("gravity".into(), "-9.81".into());
        physics.insert("physics_step".into(), "0.016666667".into());
        physics.insert("ccd".into(), "on".into());
        physics.insert("substeps".into(), "1".into());
        physics.insert("no_collisions".into(), "off".into());
        physics.insert("telemetry_record".into(), "off".into());
        physics.insert("combustion_enabled".into(), "off".into());
        physics.insert("reaction_rate".into(), "0.1".into());
        physics.insert("heat_release".into(), "1000.0".into());
        physics.insert("ambient_temp".into(), "293.15".into());
        physics.insert("stoichiometric_ratio".into(), "1.0".into());

        let mut ai = HashMap::new();
        ai.insert("ai_update_rate".into(), "10".into());
        ai.insert("ai_debug".into(), "off".into());
        ai.insert("show_behavior_trees".into(), "off".into());
        ai.insert("show_pathfinding".into(), "off".into());
        ai.insert("reaction_multiplier".into(), "1.0".into());
        ai.insert("enable_learning".into(), "off".into());
        ai.insert("difficulty".into(), "1.0".into());
        ai.insert("nerd_model_path".into(), "path/to/model.onnx".into());
        ai.insert("nerd_enabled".into(), "off".into());

        let mut world = HashMap::new();
        world.insert("world_seed".into(), "42".into());
        world.insert("biome_lod_enabled".into(), "on".into());
        world.insert("octave_multiplier".into(), "1.0".into());

        sections.insert("dev".into(), dev);
        sections.insert("gameplay".into(), gameplay);
        sections.insert("network".into(), network);
        sections.insert("render".into(), render);
        sections.insert("physics".into(), physics);
        sections.insert("ai".into(), ai);
        sections.insert("world".into(), world);

        Self { sections }
    }
}

impl GameConfig {
    pub fn load(path: &Path) -> Self {
        let mut config = Self::default();

        if !path.exists() {
            log::warn!("game.ini not found, using defaults");
            return config;
        }

        let loaded_sections = cuii3d_common::config_parser::IniParser::load_recursive(path);
        for (sec, vals) in loaded_sections {
            config.sections
                .entry(sec)
                .or_insert_with(HashMap::new)
                .extend(vals);
        }

        config
    }

    pub fn new() -> Self {
        Self::load(Path::new("../../config/game.ini"))
    }

    pub fn nerd_console(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("nerd_console"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn console_toggle_key(&self) -> ConsoleKey {
        self.sections
            .get("dev")
            .and_then(|s| s.get("console_toggle_key"))
            .map(|v| ConsoleKey::from_str(v))
            .unwrap_or_default()
    }

    pub fn time_scale(&self) -> f32 {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("timescale"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn spawn_multiplier(&self) -> f32 {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("spawnmultiplier"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn gravity(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("gravity"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(-9.81)
    }

    pub fn cheats(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("cheats"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn wireframe(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("wireframe"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn physics_debug(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("physics_debug"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn show_fps(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("show_fps"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn show_profiler(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("show_profiler"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn entity_labels(&self) -> bool {
        self.sections
            .get("dev")
            .and_then(|s| s.get("entity_labels"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn render_tier(&self) -> u32 {
        self.sections
            .get("render")
            .and_then(|s| s.get("render_tier"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    pub fn resolution_scale(&self) -> f32 {
        self.sections
            .get("render")
            .and_then(|s| s.get("resolution_scale"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(100.0)
    }

    pub fn shadows(&self) -> bool {
        self.sections
            .get("render")
            .and_then(|s| s.get("shadows"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn vsync(&self) -> bool {
        self.sections
            .get("render")
            .and_then(|s| s.get("vsync"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn ai_update_rate(&self) -> f32 {
        self.sections
            .get("ai")
            .and_then(|s| s.get("ai_update_rate"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(10.0)
    }

    pub fn telemetry_record(&self) -> bool {
        self.sections
            .get("physics")
            .and_then(|s| s.get("telemetry_record"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn combustion_enabled(&self) -> bool {
        self.sections
            .get("physics")
            .and_then(|s| s.get("combustion_enabled"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn reaction_rate(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("reaction_rate"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.1)
    }

    pub fn heat_release(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("heat_release"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1000.0)
    }

    pub fn ambient_temp(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("ambient_temp"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(293.15)
    }

    pub fn stoichiometric_ratio(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("stoichiometric_ratio"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn deform_budget_ms(&self) -> f32 {
        self.sections
            .get("render")
            .and_then(|s| s.get("deform_budget_ms"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn max_deform_primitives(&self) -> u32 {
        self.sections
            .get("render")
            .and_then(|s| s.get("max_deform_primitives"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(32)
    }

    pub fn world_seed(&self) -> u64 {
        self.sections
            .get("world")
            .and_then(|s| s.get("world_seed"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(42)
    }

    pub fn biome_lod_enabled(&self) -> bool {
        self.sections
            .get("world")
            .and_then(|s| s.get("biome_lod_enabled"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn octave_multiplier(&self) -> f32 {
        self.sections
            .get("world")
            .and_then(|s| s.get("octave_multiplier"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn nerd_model_path(&self) -> String {
        self.sections
            .get("ai")
            .and_then(|s| s.get("nerd_model_path"))
            .cloned()
            .unwrap_or_else(|| "path/to/model.onnx".to_string())
    }

    pub fn nerd_enabled(&self) -> bool {
        self.sections
            .get("ai")
            .and_then(|s| s.get("nerd_enabled"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }
}

pub fn get_config() -> GameConfig {
    GameConfig::new()
}
