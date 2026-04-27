//! Dev Console - Developer controls for adjusting server parameters at runtime.
//!
//! Accessible in dev builds by pressing the configured toggle key (default ~).
//! Enable via game.ini: [Dev] NeRD_Console=on
//!
//! // Rust guideline compliant 2026-02-21

use crate::game_config::get_config;
use crate::game_config::GameConfig;

/// Server parameters controllable via the dev console.
#[derive(Debug, Clone, Copy)]
pub struct DevConsoleParams {
    pub time_scale: f32,
    pub gravity: f32,
    pub spawn_rate_multiplier: f32,
    pub enable_cheats: bool,
    pub show_debug: bool,
    pub wireframe: bool,
    pub physics_debug: bool,
    pub entity_labels: bool,
}

impl Default for DevConsoleParams {
    fn default() -> Self {
        Self {
            time_scale: 1.0,
            gravity: -9.81,
            spawn_rate_multiplier: 1.0,
            enable_cheats: false,
            show_debug: false,
            wireframe: false,
            physics_debug: false,
            entity_labels: false,
        }
    }
}

impl DevConsoleParams {
    pub fn sync_from_config(&mut self, config: &GameConfig) {
        self.time_scale = config.time_scale();
        self.gravity = config.gravity();
        self.spawn_rate_multiplier = config.spawn_multiplier();
        self.enable_cheats = config.cheats();
        self.show_debug = config.show_profiler();
        self.wireframe = config.wireframe();
        self.physics_debug = config.physics_debug();
        self.entity_labels = config.entity_labels();
    }
}

impl DevConsoleParams {
    pub fn set_time_scale(&mut self, value: f32) {
        self.time_scale = value.clamp(0.0, 10.0);
    }
    pub fn set_gravity(&mut self, value: f32) {
        self.gravity = value;
    }
    pub fn set_spawn_multiplier(&mut self, value: f32) {
        self.spawn_rate_multiplier = value.clamp(0.0, 10.0);
    }
    pub fn toggle_cheats(&mut self) {
        self.enable_cheats = !self.enable_cheats;
    }
    pub fn toggle_debug(&mut self) {
        self.show_debug = !self.show_debug;
    }
    pub fn toggle_wireframe(&mut self) {
        self.wireframe = !self.wireframe;
    }
    pub fn toggle_physics_debug(&mut self) {
        self.physics_debug = !self.physics_debug;
    }
    pub fn toggle_entity_labels(&mut self) {
        self.entity_labels = !self.entity_labels;
    }
}

/// Developer console for runtime parameter adjustment.
#[derive(Debug, Default)]
pub struct DevConsole {
    pub params: DevConsoleParams,
    pub is_open: bool,
    pub active_tab: usize,
    enabled: bool,
}

impl DevConsole {
    pub fn new() -> Self {
        let config = get_config();
        let enabled = config.nerd_console();
        let mut params = DevConsoleParams::default();
        params.sync_from_config(&config);
        Self {
            params,
            is_open: false,
            active_tab: 0,
            enabled,
        }
    }

    pub fn toggle(&mut self) {
        if self.enabled {
            self.is_open = !self.is_open;
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn sync_params(&mut self) {
        self.params.sync_from_config(&get_config());
    }

    pub fn apply_command(&mut self, cmd: &str) -> bool {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return false;
        }

        match parts[0].to_lowercase().as_str() {
            "time" | "timescale" => {
                if let Some(v) = parts.get(1).and_then(|v| v.parse().ok()) {
                    self.params.set_time_scale(v);
                    return true;
                }
            }
            "gravity" | "grav" => {
                if let Some(v) = parts.get(1).and_then(|v| v.parse().ok()) {
                    self.params.set_gravity(v);
                    return true;
                }
            }
            "spawn" => {
                if let Some(v) = parts.get(1).and_then(|v| v.parse().ok()) {
                    self.params.set_spawn_multiplier(v);
                    return true;
                }
            }
            "cheats" => {
                self.params.toggle_cheats();
                return true;
            }
            "debug" | "dbg" => {
                self.params.toggle_debug();
                return true;
            }
            "wire" | "wireframe" => {
                self.params.toggle_wireframe();
                return true;
            }
            "phys" | "physics" => {
                self.params.toggle_physics_debug();
                return true;
            }
            "labels" | "entities" => {
                self.params.toggle_entity_labels();
                return true;
            }
            "close" | "quit" | "exit" => {
                self.is_open = false;
                return true;
            }
            "help" | "?" => {
                return true;
            }
            _ => {}
        }
        false
    }
}
