//! Configuration management for the Cuii3D client.
//! Handles loading and saving of game settings to game.ini.
//!
//! // Rust guideline compliant 2026-02-21

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use cuii3d_gateway::config::{GameSettings, GraphicsQuality, UiTheme};


pub struct ConfigManager {
    path: PathBuf,
}

impl ConfigManager {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn load(&self) -> GameSettings {
        let sections = cuii3d_common::config_parser::IniParser::load_recursive(&self.path);
        let mut settings = GameSettings::default();

        if let Some(settings_section) = sections.get("settings") {
            if let Some(v) = settings_section.get("resolution") {
                settings.resolution = v.clone();
            }
            if let Some(v) = settings_section.get("fullscreen") {
                settings.fullscreen =
                    v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = settings_section.get("volume_master") {
                settings.volume_master = v.parse().unwrap_or(settings.volume_master);
            }
            if let Some(v) = settings_section.get("graphics_quality") {
                settings.graphics_quality =
                    GraphicsQuality::from_str(v).unwrap_or(settings.graphics_quality);
            }
            if let Some(v) = settings_section.get("ui_theme") {
                settings.ui_theme = UiTheme::from_str(v).unwrap_or(settings.ui_theme);
            }
            if let Some(v) = settings_section.get("editor_layout_saved") {
                settings.editor_layout_saved =
                    v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
            }
        }

        if let Some(comb) = sections.get("combustion") {
            if let Some(v) = comb.get("enabled") {
                settings.combustion_enabled = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = comb.get("grid_resolution") {
                settings.combustion_grid_resolution = v.parse().unwrap_or(settings.combustion_grid_resolution);
            }
            if let Some(v) = comb.get("cell_size") {
                settings.combustion_cell_size = v.parse().unwrap_or(settings.combustion_cell_size);
            }
            if let Some(v) = comb.get("default_fuel_density") {
                settings.combustion_default_fuel_density = v.parse().unwrap_or(settings.combustion_default_fuel_density);
            }
            if let Some(v) = comb.get("default_ignition_temp") {
                settings.combustion_default_ignition_temp = v.parse().unwrap_or(settings.combustion_default_ignition_temp);
            }
            if let Some(v) = comb.get("ignition_temperature_boost") {
                settings.combustion_ignition_temperature_boost = v.parse().unwrap_or(settings.combustion_ignition_temperature_boost);
            }
            if let Some(v) = comb.get("fire_spread_rate") {
                settings.combustion_fire_spread_rate = v.parse().unwrap_or(settings.combustion_fire_spread_rate);
            }
            if let Some(v) = comb.get("radiative_cooldown") {
                settings.combustion_radiative_cooldown = v.parse().unwrap_or(settings.combustion_radiative_cooldown);
            }
        }

        if let Some(env) = sections.get("environment") {
            if let Some(v) = env.get("vegetation_flammability_modifier") {
                settings.env_vegetation_flammability_modifier = v.parse().unwrap_or(settings.env_vegetation_flammability_modifier);
            }
            if let Some(v) = env.get("humidity_fire_suppression") {
                settings.env_humidity_fire_suppression = v.parse().unwrap_or(settings.env_humidity_fire_suppression);
            }
            if let Some(v) = env.get("max_temperature") {
                settings.env_max_temperature = v.parse().unwrap_or(settings.env_max_temperature);
            }
            if let Some(v) = env.get("min_temperature") {
                settings.env_min_temperature = v.parse().unwrap_or(settings.env_min_temperature);
            }
        }

        if let Some(lai) = sections.get("latticeai") {
            if let Some(v) = lai.get("optimal_temperature_low") {
                settings.ai_optimal_temperature_low = v.parse().unwrap_or(settings.ai_optimal_temperature_low);
            }
            if let Some(v) = lai.get("optimal_temperature_high") {
                settings.ai_optimal_temperature_high = v.parse().unwrap_or(settings.ai_optimal_temperature_high);
            }
            if let Some(v) = lai.get("stress_temperature_low") {
                settings.ai_stress_temperature_low = v.parse().unwrap_or(settings.ai_stress_temperature_low);
            }
            if let Some(v) = lai.get("stress_temperature_high") {
                settings.ai_stress_temperature_high = v.parse().unwrap_or(settings.ai_stress_temperature_high);
            }
            if let Some(v) = lai.get("aggression_decay_rate") {
                settings.ai_aggression_decay_rate = v.parse().unwrap_or(settings.ai_aggression_decay_rate);
            }
            if let Some(v) = lai.get("energy_consumption_rate") {
                settings.ai_energy_consumption_rate = v.parse().unwrap_or(settings.ai_energy_consumption_rate);
            }
            if let Some(v) = lai.get("max_aggression") {
                settings.ai_max_aggression = v.parse().unwrap_or(settings.ai_max_aggression);
            }
            if let Some(v) = lai.get("min_viable_population") {
                settings.ai_min_viable_population = v.parse().unwrap_or(settings.ai_min_viable_population);
            }
        }

        if let Some(srv) = sections.get("server") {
            if let Some(v) = srv.get("combustion_tick_rate") {
                settings.server_combustion_tick_rate = v.parse().unwrap_or(settings.server_combustion_tick_rate);
            }
            if let Some(v) = srv.get("auto_save_interval") {
                settings.server_auto_save_interval = v.parse().unwrap_or(settings.server_auto_save_interval);
            }
            if let Some(v) = srv.get("max_creatures_per_region") {
                settings.server_max_creatures_per_region = v.parse().unwrap_or(settings.server_max_creatures_per_region);
            }
            if let Some(v) = srv.get("enable_creature_ai") {
                settings.server_enable_creature_ai = v.eq_ignore_ascii_case("on");
            }
        }

        if let Some(dev) = sections.get("dev") {
            if let Some(v) = dev.get("enable_combustion_debug") {
                settings.dev_enable_combustion_debug = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = dev.get("log_combustion_events") {
                settings.dev_log_combustion_events = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = dev.get("verbose_creature_updates") {
                settings.dev_verbose_creature_updates = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = dev.get("physics_substeps") {
                settings.dev_physics_substeps = v.parse().unwrap_or(settings.dev_physics_substeps);
            }
        }

        if let Some(net) = sections.get("network") {
            if let Some(v) = net.get("combustion_state_sync_rate") {
                settings.net_combustion_state_sync_rate = v.parse().unwrap_or(settings.net_combustion_state_sync_rate);
            }
            if let Some(v) = net.get("creature_update_batch_size") {
                settings.net_creature_update_batch_size = v.parse().unwrap_or(settings.net_creature_update_batch_size);
            }
        }

        if let Some(sec) = sections.get("security") {
            if let Some(v) = sec.get("validate_creature_updates") {
                settings.sec_validate_creature_updates = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = sec.get("max_temperature_exposure") {
                settings.sec_max_temperature_exposure = v.parse().unwrap_or(settings.sec_max_temperature_exposure);
            }
            if let Some(v) = sec.get("require_auth_for_advanced_commands") {
                settings.sec_require_auth_for_advanced_commands = v.eq_ignore_ascii_case("on");
            }
        }

        if let Some(phys) = sections.get("physics") {
            if let Some(v) = phys.get("combustion_enabled") {
                settings.combustion_enabled = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = phys.get("reaction_rate") {
                settings.reaction_rate = v.parse().unwrap_or(settings.reaction_rate);
            }
            if let Some(v) = phys.get("heat_release") {
                settings.heat_release = v.parse().unwrap_or(settings.heat_release);
            }
            if let Some(v) = phys.get("ambient_temp") {
                settings.ambient_temp = v.parse().unwrap_or(settings.ambient_temp);
            }
            if let Some(v) = phys.get("stoichiometric_ratio") {
                settings.stoichiometric_ratio = v.parse().unwrap_or(settings.stoichiometric_ratio);
            }
        }

        if let Some(rend) = sections.get("render") {
            if let Some(v) = rend.get("deform_budget_ms") {
                settings.deform_budget_ms = v.parse().unwrap_or(settings.deform_budget_ms);
            }
            if let Some(v) = rend.get("max_deform_primitives") {
                settings.max_deform_primitives =
                    v.parse().unwrap_or(settings.max_deform_primitives);
            }
        }

        if let Some(world) = sections.get("world") {
            if let Some(v) = world.get("world_seed") {
                settings.world_seed = v.parse().unwrap_or(settings.world_seed);
            }
            if let Some(v) = world.get("biome_lod_enabled") {
                settings.biome_lod_enabled = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = world.get("octave_multiplier") {
                settings.octave_multiplier = v.parse().unwrap_or(settings.octave_multiplier);
            }
        }

        if let Some(menu) = sections.get("mainmenuscene") {
            if let Some(v) = menu.get("speed") {
                settings.main_menu_speed = v.parse().unwrap_or(settings.main_menu_speed);
            }
            if let Some(v) = menu.get("combustion_enabled") {
                settings.main_menu_combustion_enabled = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = menu.get("wildlife_enabled") {
                settings.main_menu_wildlife_enabled = v.eq_ignore_ascii_case("on");
            }
            if let Some(v) = menu.get("camera_fade_duration") {
                settings.main_menu_camera_fade_duration = v.parse().unwrap_or(settings.main_menu_camera_fade_duration);
            }
            if let Some(v) = menu.get("demo_seed") {
                settings.main_menu_demo_seed = v.parse().unwrap_or(settings.main_menu_demo_seed);
            }
        }

        settings
    }

// Removed load_recursive and parse_include_path as they are now in cuii3d-common::config_parser

    pub fn save(&self, settings: &GameSettings) -> std::io::Result<()> {
        let mut content = String::new();
        content.push_str("[settings]\n");
        content.push_str(&format!("resolution={}\n", settings.resolution));
        content.push_str(&format!("fullscreen={}\n", settings.fullscreen));
        content.push_str(&format!("volume_master={}\n", settings.volume_master));
        content.push_str(&format!(
            "graphics_quality={}\n",
            settings.graphics_quality.as_str()
        ));
        content.push_str(&format!("ui_theme={}\n", settings.ui_theme.as_str()));
        content.push_str(&format!(
            "editor_layout_saved={}\n",
            settings.editor_layout_saved
        ));

        content.push_str("\n[combustion]\n");
        content.push_str(&format!(
            "enabled={}\n",
            if settings.combustion_enabled { "on" } else { "off" }
        ));
        content.push_str(&format!("grid_resolution={}\n", settings.combustion_grid_resolution));
        content.push_str(&format!("cell_size={}\n", settings.combustion_cell_size));
        content.push_str(&format!("default_fuel_density={}\n", settings.combustion_default_fuel_density));
        content.push_str(&format!("default_ignition_temp={}\n", settings.combustion_default_ignition_temp));
        content.push_str(&format!("ignition_temperature_boost={}\n", settings.combustion_ignition_temperature_boost));
        content.push_str(&format!("fire_spread_rate={}\n", settings.combustion_fire_spread_rate));
        content.push_str(&format!("radiative_cooldown={}\n", settings.combustion_radiative_cooldown));

        content.push_str("\n[environment]\n");
        content.push_str(&format!("vegetation_flammability_modifier={}\n", settings.env_vegetation_flammability_modifier));
        content.push_str(&format!("humidity_fire_suppression={}\n", settings.env_humidity_fire_suppression));
        content.push_str(&format!("max_temperature={}\n", settings.env_max_temperature));
        content.push_str(&format!("min_temperature={}\n", settings.env_min_temperature));

        content.push_str("\n[latticeai]\n");
        content.push_str(&format!("optimal_temperature_low={}\n", settings.ai_optimal_temperature_low));
        content.push_str(&format!("optimal_temperature_high={}\n", settings.ai_optimal_temperature_high));
        content.push_str(&format!("stress_temperature_low={}\n", settings.ai_stress_temperature_low));
        content.push_str(&format!("stress_temperature_high={}\n", settings.ai_stress_temperature_high));
        content.push_str(&format!("aggression_decay_rate={}\n", settings.ai_aggression_decay_rate));
        content.push_str(&format!("energy_consumption_rate={}\n", settings.ai_energy_consumption_rate));
        content.push_str(&format!("max_aggression={}\n", settings.ai_max_aggression));
        content.push_str(&format!("min_viable_population={}\n", settings.ai_min_viable_population));

        content.push_str("\n[server]\n");
        content.push_str(&format!("combustion_tick_rate={}\n", settings.server_combustion_tick_rate));
        content.push_str(&format!("auto_save_interval={}\n", settings.server_auto_save_interval));
        content.push_str(&format!("max_creatures_per_region={}\n", settings.server_max_creatures_per_region));
        content.push_str(&format!(
            "enable_creature_ai={}\n",
            if settings.server_enable_creature_ai { "on" } else { "off" }
        ));

        content.push_str("\n[dev]\n");
        content.push_str(&format!(
            "enable_combustion_debug={}\n",
            if settings.dev_enable_combustion_debug { "on" } else { "off" }
        ));
        content.push_str(&format!(
            "log_combustion_events={}\n",
            if settings.dev_log_combustion_events { "on" } else { "off" }
        ));
        content.push_str(&format!(
            "verbose_creature_updates={}\n",
            if settings.dev_verbose_creature_updates { "on" } else { "off" }
        ));
        content.push_str(&format!("physics_substeps={}\n", settings.dev_physics_substeps));

        content.push_str("\n[network]\n");
        content.push_str(&format!("combustion_state_sync_rate={}\n", settings.net_combustion_state_sync_rate));
        content.push_str(&format!("creature_update_batch_size={}\n", settings.net_creature_update_batch_size));

        content.push_str("\n[security]\n");
        content.push_str(&format!(
            "validate_creature_updates={}\n",
            if settings.sec_validate_creature_updates { "on" } else { "off" }
        ));
        content.push_str(&format!("max_temperature_exposure={}\n", settings.sec_max_temperature_exposure));
        content.push_str(&format!(
            "require_auth_for_advanced_commands={}\n",
            if settings.sec_require_auth_for_advanced_commands { "on" } else { "off" }
        ));

        content.push_str("\n[physics]\n");
        content.push_str(&format!(
            "combustion_enabled={}\n",
            if settings.combustion_enabled {
                "on"
            } else {
                "off"
            }
        ));
        content.push_str(&format!("reaction_rate={}\n", settings.reaction_rate));
        content.push_str(&format!("heat_release={}\n", settings.heat_release));
        content.push_str(&format!("ambient_temp={}\n", settings.ambient_temp));
        content.push_str(&format!(
            "stoichiometric_ratio={}\n",
            settings.stoichiometric_ratio
        ));

        content.push_str("\n[render]\n");
        content.push_str(&format!("deform_budget_ms={}\n", settings.deform_budget_ms));
        content.push_str(&format!(
            "max_deform_primitives={}\n",
            settings.max_deform_primitives
        ));

        content.push_str("\n[world]\n");
        content.push_str(&format!("world_seed={}\n", settings.world_seed));
        content.push_str(&format!(
            "biome_lod_enabled={}\n",
            if settings.biome_lod_enabled {
                "on"
            } else {
                "off"
            }
        ));
        content.push_str(&format!(
            "octave_multiplier={}\n",
            settings.octave_multiplier
        ));

        content.push_str("\n[mainmenuscene]\n");
        content.push_str(&format!("speed={}\n", settings.main_menu_speed));
        content.push_str(&format!(
            "combustion_enabled={}\n",
            if settings.main_menu_combustion_enabled { "on" } else { "off" }
        ));
        content.push_str(&format!(
            "wildlife_enabled={}\n",
            if settings.main_menu_wildlife_enabled { "on" } else { "off" }
        ));
        content.push_str(&format!("camera_fade_duration={}\n", settings.main_menu_camera_fade_duration));
        content.push_str(&format!("demo_seed={}\n", settings.main_menu_demo_seed));

        fs::write(&self.path, content)
    }
}
