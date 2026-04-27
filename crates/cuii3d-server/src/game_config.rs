//! Server Game Configuration Loader
//!
//! Parses server-side game.ini for dedicated server operation settings.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct GameConfig {
    sections: HashMap<String, HashMap<String, String>>,
}

impl Default for GameConfig {
    fn default() -> Self {
        let mut sections = HashMap::new();

        let mut server = HashMap::new();
        server.insert("bind_address".into(), "0.0.0.0:8080".into());
        server.insert("max_players".into(), "64".into());
        server.insert("tick_rate".into(), "60".into());
        server.insert("player_timeout".into(), "30".into());

        let mut network = HashMap::new();
        network.insert("enable_lag_compensation".into(), "on".into());
        network.insert("enable_delta_compression".into(), "on".into());
        network.insert("snapshot_interval".into(), "2".into());

        let mut gameplay = HashMap::new();
        gameplay.insert("time_scale".into(), "1.0".into());
        gameplay.insert("spawn_rate".into(), "1.0".into());
        gameplay.insert("friendly_fire".into(), "off".into());
        gameplay.insert("round_time".into(), "0".into());

        let mut physics = HashMap::new();
        physics.insert("gravity".into(), "-9.81".into());
        physics.insert("physics_step".into(), "0.016666667".into());
        physics.insert("enable_ccd".into(), "on".into());

        let mut security = HashMap::new();
        security.insert("enable_anti_cheat".into(), "on".into());
        security.insert("max_connections_per_ip".into(), "3".into());
        security.insert("ban_list_path".into(), "data/ban_list.json".into());

        sections.insert("server".into(), server);
        sections.insert("network".into(), network);
        sections.insert("gameplay".into(), gameplay);
        sections.insert("physics".into(), physics);
        sections.insert("security".into(), security);

        Self { sections }
    }
}

impl GameConfig {
    pub fn load(path: &Path) -> Self {
        let sections = cuii3d_common::config_parser::IniParser::load_recursive(path);
        let mut config = Self::default();
        
        for (sec, vals) in sections {
            if let Some(section) = config.sections.get_mut(&sec) {
                section.extend(vals);
            }
        }
        config
    }

    pub fn new() -> Self {
        Self::load(Path::new("../../config/server.ini"))
    }

    pub fn bind_address(&self) -> String {
        self.sections
            .get("server")
            .and_then(|s| s.get("bind_address"))
            .cloned()
            .unwrap_or_else(|| "0.0.0.0:8080".into())
    }

    pub fn max_players(&self) -> u32 {
        self.sections
            .get("server")
            .and_then(|s| s.get("max_players"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(64)
    }

    pub fn tick_rate(&self) -> u32 {
        self.sections
            .get("server")
            .and_then(|s| s.get("tick_rate"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(60)
    }

    pub fn player_timeout(&self) -> u64 {
        self.sections
            .get("server")
            .and_then(|s| s.get("player_timeout"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(30)
    }

    pub fn enable_lag_compensation(&self) -> bool {
        self.sections
            .get("network")
            .and_then(|s| s.get("enable_lag_compensation"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn enable_delta_compression(&self) -> bool {
        self.sections
            .get("network")
            .and_then(|s| s.get("enable_delta_compression"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn snapshot_interval(&self) -> u32 {
        self.sections
            .get("network")
            .and_then(|s| s.get("snapshot_interval"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(2)
    }

    pub fn time_scale(&self) -> f32 {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("time_scale"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn spawn_rate(&self) -> f32 {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("spawn_rate"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn friendly_fire(&self) -> bool {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("friendly_fire"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(false)
    }

    pub fn round_time(&self) -> u32 {
        self.sections
            .get("gameplay")
            .and_then(|s| s.get("round_time"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    pub fn gravity(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("gravity"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(-9.81)
    }

    pub fn physics_step(&self) -> f32 {
        self.sections
            .get("physics")
            .and_then(|s| s.get("physics_step"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.016666667)
    }

    pub fn enable_ccd(&self) -> bool {
        self.sections
            .get("physics")
            .and_then(|s| s.get("enable_ccd"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn enable_anti_cheat(&self) -> bool {
        self.sections
            .get("security")
            .and_then(|s| s.get("enable_anti_cheat"))
            .map(|v| v.eq_ignore_ascii_case("on"))
            .unwrap_or(true)
    }

    pub fn max_connections_per_ip(&self) -> u32 {
        self.sections
            .get("security")
            .and_then(|s| s.get("max_connections_per_ip"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(3)
    }

    pub fn ban_list_path(&self) -> String {
        self.sections
            .get("security")
            .and_then(|s| s.get("ban_list_path"))
            .cloned()
            .unwrap_or_else(|| "data/ban_list.json".into())
    }
}

pub fn get_config() -> GameConfig {
    GameConfig::new()
}
// Rust guideline compliant 2026-02-21
