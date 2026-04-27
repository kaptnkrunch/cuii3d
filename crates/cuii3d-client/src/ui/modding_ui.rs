//! Modding interface for asset and script management
//!
//! This module provides the UI for the Modding Hub, allowing creators to manage
//! assets, scripts, and mod manifests.
//!
//! Rust guideline compliant 2026-02-21

use crate::ui::style::{BRIGHT_CYAN, VIVID_ORANGE};
use imgui::{StyleColor, Ui};

/// Manages the modding interface state and rendering
#[derive(Debug)]
pub struct ModdingManager {
    asset_filter: String,
    script_filter: String,
    api_filter: String,
    mod_name: String,
    mod_version: String,
    mod_author: String,
    mod_description: String,
    active_scripts: Vec<(String, bool)>,
    available_api_functions: Vec<String>,
}

impl ModdingManager {
    pub fn new() -> Self {
        Self {
            asset_filter: String::new(),
            script_filter: String::new(),
            api_filter: String::new(),
            mod_name: "New Mod".to_string(),
            mod_version: "0.1.0".to_string(),
            mod_author: "Unknown".to_string(),
            mod_description: "A wonderful new mod for Cuii3D".to_string(),
            active_scripts: vec![
                ("player_physics_override.lua".to_string(), true),
                ("custom_lighting_fx.lua".to_string(), false),
                ("entity_spawner_ext.lua".to_string(), true),
            ],
            available_api_functions: vec![
                "set_entity_position(entity, pos)".to_string(),
                "spawn_entity(blueprint, pos)".to_string(),
                "get_entity_transform(entity)".to_string(),
                "set_light_intensity(light, value)".to_string(),
                "play_sound(event, position)".to_string(),
                "create_particle_system(effect, pos)".to_string(),
            ],
        }
    }

    pub fn render(&mut self, ui: &Ui) {
        ui.window("Modding Hub")
            .position([400.0, 100.0], imgui::Condition::FirstUseEver)
            .size([600.0, 700.0], imgui::Condition::FirstUseEver)
            .build(|| {
                ui.text_colored(BRIGHT_CYAN, "MODDING INTERFACE");
                ui.separator();

                ui.columns(2, "modding_main_grid", true);

                // Left Column: Asset Pipeline & Script Manager
                self.render_asset_pipeline(ui);
                ui.spacing();
                self.render_script_manager(ui);

                ui.next_column();

                // Right Column: API Browser & Manifest Editor
                self.render_api_browser(ui);
                ui.spacing();
                self.render_manifest_editor(ui);

                ui.columns(1, "", false);
            });
    }

    fn render_asset_pipeline(&mut self, ui: &Ui) {
        ui.text_colored([0.7, 0.7, 0.7, 1.0], "ASSET PIPELINE");
        ui.separator();

        ui.input_text("Search Assets", &mut self.asset_filter)
            .build();

        ui.child_window("asset_list")
            .size([0.0, 150.0])
            .border(true)
            .build(|| {
                let assets = [
                    "mesh_player.obj",
                    "tex_wall_diffuse.png",
                    "mesh_tree_low.obj",
                    "tex_skybox.hdr",
                ];
                for asset in assets {
                    if self.asset_filter.is_empty() || asset.contains(&self.asset_filter) {
                        ui.selectable(asset);
                    }
                }
            });

        ui.spacing();

        let _btn_color = ui.push_style_color(StyleColor::Button, VIVID_ORANGE);
        let _btn_hover = ui.push_style_color(StyleColor::ButtonHovered, [0.8, 0.3, 0.0, 1.0]);

        ui.columns(2, "asset_actions", false);
        if ui.button("Import Asset") {
            // TODO: Implement file dialog
        }
        ui.next_column();
        if ui.button("Export Asset") {
            // TODO: Implement file dialog
        }
        ui.columns(1, "", false);
    }

    fn render_script_manager(&mut self, ui: &Ui) {
        ui.text_colored([0.7, 0.7, 0.7, 1.0], "SCRIPT MANAGER");
        ui.separator();

        ui.input_text("Filter Scripts", &mut self.script_filter)
            .build();

        ui.child_window("script_list")
            .size([0.0, 150.0])
            .border(true)
            .build(|| {
                for (name, enabled) in &mut self.active_scripts {
                    if self.script_filter.is_empty() || name.contains(&self.script_filter) {
                        ui.checkbox(name, enabled);
                    }
                }
            });
    }

    fn render_api_browser(&mut self, ui: &Ui) {
        ui.text_colored([0.7, 0.7, 0.7, 1.0], "API BROWSER");
        ui.separator();

        ui.input_text("Search API", &mut self.api_filter).build();

        ui.child_window("api_list")
            .size([0.0, 250.0])
            .border(true)
            .build(|| {
                for func in &self.available_api_functions {
                    if self.api_filter.is_empty() || func.contains(&self.api_filter) {
                        let _color = ui.push_style_color(StyleColor::Text, BRIGHT_CYAN);
                        ui.text(func);
                    }
                }
            });
    }

    fn render_manifest_editor(&mut self, ui: &Ui) {
        ui.text_colored([0.7, 0.7, 0.7, 1.0], "MANIFEST EDITOR");
        ui.separator();

        ui.input_text("Mod Name", &mut self.mod_name).build();
        ui.input_text("Version", &mut self.mod_version).build();
        ui.input_text("Author", &mut self.mod_author).build();

        ui.spacing();
        ui.text("Description");
        ui.input_text_multiline("##desc", &mut self.mod_description, [0.0, 80.0])
            .build();

        ui.spacing();
        let _btn_color = ui.push_style_color(StyleColor::Button, VIVID_ORANGE);
        if ui.button("Save Manifest") {
            // TODO: Save to disk
        }
    }
}

impl Default for ModdingManager {
    fn default() -> Self {
        Self::new()
    }
}
