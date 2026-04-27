//! Game and server configuration types.

#[derive(Debug, Clone)]
pub struct GameSettings {
    pub game_name: String,
    pub difficulty: u32,
    pub resolution: String,
    pub fullscreen: bool,
    pub volume_master: f32,
    pub graphics_quality: GraphicsQuality,
    pub ui_theme: UiTheme,
    pub editor_layout_saved: bool,
    pub combustion_enabled: bool,
    pub combustion_grid_resolution: u32,
    pub combustion_cell_size: f32,
    pub combustion_default_fuel_density: f32,
    pub combustion_default_ignition_temp: f32,
    pub combustion_ignition_temperature_boost: f32,
    pub combustion_fire_spread_rate: f32,
    pub combustion_radiative_cooldown: f32,
    pub env_vegetation_flammability_modifier: f32,
    pub env_humidity_fire_suppression: f32,
    pub env_max_temperature: f32,
    pub env_min_temperature: f32,
    pub ai_optimal_temperature_low: f32,
    pub ai_optimal_temperature_high: f32,
    pub ai_stress_temperature_low: f32,
    pub ai_stress_temperature_high: f32,
    pub ai_aggression_decay_rate: f32,
    pub ai_energy_consumption_rate: f32,
    pub ai_max_aggression: f32,
    pub ai_min_viable_population: u32,
    pub server_combustion_tick_rate: u32,
    pub server_auto_save_interval: u32,
    pub server_max_creatures_per_region: u32,
    pub server_enable_creature_ai: bool,
    pub dev_enable_combustion_debug: bool,
    pub dev_log_combustion_events: bool,
    pub dev_verbose_creature_updates: bool,
    pub dev_physics_substeps: u32,
    pub net_combustion_state_sync_rate: u32,
    pub net_creature_update_batch_size: u32,
    pub sec_validate_creature_updates: bool,
    pub sec_max_temperature_exposure: f32,
    pub sec_require_auth_for_advanced_commands: bool,
    pub reaction_rate: f32,
    pub heat_release: f32,
    pub ambient_temp: f32,
    pub stoichiometric_ratio: f32,
    pub deform_budget_ms: f32,
    pub max_deform_primitives: u32,
    pub world_seed: u64,
    pub biome_lod_enabled: bool,
    pub octave_multiplier: f32,
    pub main_menu_speed: f32,
    pub main_menu_combustion_enabled: bool,
    pub main_menu_wildlife_enabled: bool,
    pub main_menu_camera_fade_duration: f32,
    pub main_menu_demo_seed: u64,
    pub nerd_model_path: String,
    pub nerd_enabled: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            game_name: "Cuii3D".to_string(),
            difficulty: 1,
            resolution: "1920x1080".to_string(),
            fullscreen: true,
            volume_master: 1.0,
            graphics_quality: GraphicsQuality::Medium,
            ui_theme: UiTheme::Classic,
            editor_layout_saved: false,
            combustion_enabled: true,
            combustion_grid_resolution: 128,
            combustion_cell_size: 1.0,
            combustion_default_fuel_density: 1.0,
            combustion_default_ignition_temp: 300.0,
            combustion_ignition_temperature_boost: 10.0,
            combustion_fire_spread_rate: 1.0,
            combustion_radiative_cooldown: 0.1,
            env_vegetation_flammability_modifier: 1.0,
            env_humidity_fire_suppression: 1.0,
            env_max_temperature: 100.0,
            env_min_temperature: -50.0,
            ai_optimal_temperature_low: 15.0,
            ai_optimal_temperature_high: 30.0,
            ai_stress_temperature_low: 0.0,
            ai_stress_temperature_high: 50.0,
            ai_aggression_decay_rate: 0.1,
            ai_energy_consumption_rate: 1.0,
            ai_max_aggression: 1.0,
            ai_min_viable_population: 10,
            server_combustion_tick_rate: 10,
            server_auto_save_interval: 300,
            server_max_creatures_per_region: 100,
            server_enable_creature_ai: true,
            dev_enable_combustion_debug: false,
            dev_log_combustion_events: false,
            dev_verbose_creature_updates: false,
            dev_physics_substeps: 1,
            net_combustion_state_sync_rate: 5,
            net_creature_update_batch_size: 32,
            sec_validate_creature_updates: true,
            sec_max_temperature_exposure: 100.0,
            sec_require_auth_for_advanced_commands: true,
            reaction_rate: 1.0,
            heat_release: 1.0,
            ambient_temp: 20.0,
            stoichiometric_ratio: 1.0,
            deform_budget_ms: 16.0,
            max_deform_primitives: 1000,
            world_seed: 12345,
            biome_lod_enabled: true,
            octave_multiplier: 1.0,
            main_menu_speed: 1.0,
            main_menu_combustion_enabled: true,
            main_menu_wildlife_enabled: true,
            main_menu_camera_fade_duration: 1.0,
            main_menu_demo_seed: 54321,
            nerd_model_path: "models/nerd_default.bin".to_string(),
            nerd_enabled: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerSettings {
    pub server_name: String,
    pub max_players: u32,
    pub tick_rate: TickRate,
    pub password: Option<String>,
    pub region: String,
    pub bind_address: String,
    pub player_timeout: u32,
    pub heartbeat_interval_secs: u32,
    pub enable_lag_compensation: bool,
    pub enable_delta_compression: bool,
    pub snapshot_interval: u32,
    pub time_scale: f32,
    pub spawn_rate: f32,
    pub friendly_fire: bool,
    pub round_time: u32,
    pub gravity: f32,
    pub physics_step: f32,
    pub enable_ccd: bool,
    pub enable_anti_cheat: bool,
    pub max_connections_per_ip: u32,
    pub ban_list_path: String,
    pub map: String,
    pub mode: String,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            server_name: "Cuii3D Server".to_string(),
            max_players: 32,
            tick_rate: TickRate::Standard,
            password: None,
            region: "US-East".to_string(),
            bind_address: "0.0.0.0:8080".to_string(),
            player_timeout: 30,
            heartbeat_interval_secs: 5,
            enable_lag_compensation: true,
            enable_delta_compression: true,
            snapshot_interval: 60,
            time_scale: 1.0,
            spawn_rate: 1.0,
            friendly_fire: false,
            round_time: 300,
            gravity: -9.81,
            physics_step: 1.0 / 60.0,
            enable_ccd: true,
            enable_anti_cheat: true,
            max_connections_per_ip: 5,
            ban_list_path: "bans.txt".to_string(),
            map: "default".to_string(),
            mode: "deathmatch".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u32)]
pub enum TickRate {
    #[default]
    Standard = 60,
    Fast = 128,
    Slow = 30,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GraphicsQuality {
    #[default]
    Medium,
    Low,
    High,
    Ultra,
}

impl std::str::FromStr for GraphicsQuality {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "ultra" => Ok(Self::Ultra),
            _ => Err(()),
        }
    }
}

impl GraphicsQuality {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Ultra => "ultra",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UiTheme {
    #[default]
    Classic,
    HighContrast,
    Laboratory,
}

impl std::str::FromStr for UiTheme {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "classic" => Ok(Self::Classic),
            "highcontrast" => Ok(Self::HighContrast),
            "laboratory" => Ok(Self::Laboratory),
            _ => Err(()),
        }
    }
}

impl UiTheme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::HighContrast => "highcontrast",
            Self::Laboratory => "laboratory",
        }
    }
}


pub struct ConfigGateway {
    game: GameSettings,
    server: ServerSettings,
}

impl ConfigGateway {
    pub fn new(game: GameSettings, server: ServerSettings) -> Self {
        Self { game, server }
    }

    pub fn game_settings(&self) -> &GameSettings {
        &self.game
    }

    pub fn server_settings(&self) -> &ServerSettings {
        &self.server
    }
}
