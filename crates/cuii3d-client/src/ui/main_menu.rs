//! Main Menu System for Cuii3D
//!
//! Full-featured main menu with server browser, mod loading, settings, and editor launch.
//! Copper/Patina theme consistent with Cuii3D branding.

use crate::ui::style::*;
use imgui::{Condition, Ui};
use std::time::Instant;

pub struct ServerEntry {
    pub name: String,
    pub address: String,
    pub players: u32,
    pub max_players: u32,
    pub ping_ms: u32,
    pub password_protected: bool,
}

pub struct ModEntry {
    pub name: String,
    pub file: String,
    pub enabled: bool,
}

#[derive(PartialEq)]
enum SubMenu {
    None,
    ServerBrowser,
    DirectConnect,
    HostServer,
    Editor,
    Mods,
    Settings,
}

pub struct MainMenu {
    pub visible: bool,
    last_refresh: Instant,
    current_submenu: SubMenu,
    submenu_alpha: f32,
    window_offset_y: f32,
    servers: Vec<ServerEntry>,
    server_connect_addr: String,
    host_name: String,
    host_description: String,
    host_port: String,
    host_max_players: u32,
    host_tick_rate: u32,
    host_password: String,
    host_seed: String,
    host_public: bool,
    installed_mods: Vec<ModEntry>,
    settings_vsync: bool,
    settings_resolution_scale: u32,
    settings_master_volume: u32,
    settings_nat_punch: bool,
}

impl MainMenu {
    pub fn new() -> Self {
        Self {
            visible: true,
            last_refresh: Instant::now(),
            current_submenu: SubMenu::None,
            submenu_alpha: 0.0,
            window_offset_y: 50.0,
            servers: Vec::new(),
            server_connect_addr: "127.0.0.1:7777".to_string(),
            host_name: "Cuii3D Server".to_string(),
            host_description: "Welcome to my Copper World".to_string(),
            host_port: "7777".to_string(),
            host_max_players: 16,
            host_tick_rate: 60,
            host_password: String::new(),
            host_seed: "0xC0FFEE".to_string(),
            host_public: true,
            installed_mods: vec![
                ModEntry {
                    name: "CopperRebels".to_string(),
                    file: "copper_rebels.cu".to_string(),
                    enabled: true,
                },
                ModEntry {
                    name: "PatinaWars".to_string(),
                    file: "patina_wars.cu".to_string(),
                    enabled: false,
                },
            ],
            settings_vsync: true,
            settings_resolution_scale: 100,
            settings_master_volume: 80,
            settings_nat_punch: true,
        }
    }

    pub fn draw<F>(&mut self, ui: &mut Ui, mut connect_callback: F)
    where
        F: FnMut(&str),
    {
        if !self.visible {
            return;
        }

        let dt = ui.io().delta_time;

        // Animate window slide-in
        if self.window_offset_y > 0.0 {
            self.window_offset_y = (self.window_offset_y - 500.0 * dt).max(0.0);
        }

        // Animate submenu alpha
        if self.current_submenu != SubMenu::None {
            self.submenu_alpha = (self.submenu_alpha + 5.0 * dt).min(1.0);
        } else {
            self.submenu_alpha = 0.0;
        }

        let display_size = ui.io().display_size;
        let win_width = 900.0;
        let win_height = 650.0;
        let pos_x = (display_size[0] - win_width) / 2.0;
        let pos_y = (display_size[1] - win_height) / 2.0 + self.window_offset_y;

        ui.window("Cuii3D Main Menu")
            .size([win_width, win_height], Condition::Always)
            .position([pos_x, pos_y], Condition::Always)
            .title_bar(false)
            .resizable(false)
            .movable(false)
            .build(|| {
                ui.dummy([0.0, 20.0]);
                ui.set_window_font_scale(1.5);
                ui.text_colored(PATINA_GREEN, "Cuii3D v2.0 Alpha");
                ui.set_window_font_scale(1.0);
                ui.text("Realtime 3D Engine");
                ui.separator();
                ui.dummy([0.0, 20.0]);

                let btn_width = win_width - 40.0;
                let btn_height = 50.0;

                if ui.button_with_size("Single Player", [btn_width, btn_height]) {
                    self.visible = false;
                }
                ui.dummy([0.0, 8.0]);

                if ui.button_with_size("Multiplayer", [btn_width, btn_height]) {
                    self.current_submenu = SubMenu::ServerBrowser;
                    self.refresh_server_list();
                }
                ui.dummy([0.0, 8.0]);

                if ui.button_with_size("Editor", [btn_width, btn_height]) {
                    self.current_submenu = SubMenu::Editor;
                }
                ui.dummy([0.0, 8.0]);

                if ui.button_with_size("Mods", [btn_width, btn_height]) {
                    self.current_submenu = SubMenu::Mods;
                }
                ui.dummy([0.0, 8.0]);

                if ui.button_with_size("Settings", [btn_width, btn_height]) {
                    self.current_submenu = SubMenu::Settings;
                }
                ui.dummy([0.0, 8.0]);

                if ui.button_with_size("Quit", [btn_width, btn_height]) {
                    std::process::exit(0);
                }
            });

        // Draw sub-menus outside the main window closure
        match self.current_submenu {
            SubMenu::ServerBrowser => self.draw_server_browser(ui, &mut connect_callback),
            SubMenu::DirectConnect => self.draw_direct_connect(ui, &mut connect_callback),
            SubMenu::HostServer => self.draw_host_server(ui, &mut connect_callback),
            SubMenu::Editor => self.draw_editor_menu(ui),
            SubMenu::Mods => self.draw_mods_menu(ui),
            SubMenu::Settings => self.draw_settings(ui),
            SubMenu::None => {}
        }
    }

    fn draw_server_browser<F>(&mut self, ui: &mut Ui, connect_callback: &mut F)
    where
        F: FnMut(&str),
    {
        let alpha = self.submenu_alpha;
        ui.window("Server Browser")
            .size([600.0, 400.0], Condition::Appearing)
            .build(|| {
                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Available Servers",
                );
                ui.separator();
                for server in &self.servers {
                    if ui.button(&format!(
                        "{} ({}/{})",
                        server.name, server.players, server.max_players
                    )) {
                        connect_callback(&server.address);
                        self.visible = false;
                    }
                }
                ui.separator();
                if ui.button("Direct Connect") {
                    self.current_submenu = SubMenu::DirectConnect;
                }
                ui.same_line();
                if ui.button("Host Server") {
                    self.current_submenu = SubMenu::HostServer;
                }
                ui.separator();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::None;
                }
            });
    }

    fn refresh_server_list(&mut self) {
        self.last_refresh = Instant::now();
        self.servers = vec![
            ServerEntry {
                name: "Patina Realm".to_string(),
                address: "127.0.0.1:7777".to_string(),
                players: 4,
                max_players: 16,
                ping_ms: 12,
                password_protected: false,
            },
            ServerEntry {
                name: "Copper Fracture".to_string(),
                address: "127.0.0.1:7778".to_string(),
                players: 12,
                max_players: 24,
                ping_ms: 28,
                password_protected: true,
            },
        ];
    }

    fn draw_direct_connect<F>(&mut self, ui: &mut Ui, connect_callback: &mut F)
    where
        F: FnMut(&str),
    {
        let alpha = self.submenu_alpha;
        ui.window("Direct Connect")
            .size([400.0, 180.0], Condition::Appearing)
            .build(|| {
                ui.text_colored([1.0, 1.0, 1.0, alpha], "Enter server address:");
                ui.separator();
                ui.input_text("Address", &mut self.server_connect_addr)
                    .build();
                ui.separator();

                let addr = self.server_connect_addr.clone();
                if ui.button("Connect") {
                    connect_callback(&addr);
                    self.visible = false;
                }
                ui.same_line();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::ServerBrowser;
                }
            });
    }

    fn draw_host_server<F>(&mut self, ui: &mut Ui, connect_callback: &mut F)
    where
        F: FnMut(&str),
    {
        let alpha = self.submenu_alpha;
        ui.window("Host Dedicated Server")
            .size([500.0, 420.0], Condition::Appearing)
            .build(|| {
                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Server Configuration",
                );
                ui.separator();

                ui.input_text("Server Name", &mut self.host_name).build();
                let _ = ui.input_text_multiline(
                    "Description",
                    &mut self.host_description,
                    [480.0, 60.0],
                );
                ui.separator();

                ui.input_text("Port", &mut self.host_port).build();
                ui.slider("Max Players", 2, 64, &mut self.host_max_players);
                ui.slider("Tick Rate", 30, 120, &mut self.host_tick_rate);
                ui.separator();

                ui.checkbox("Public Server", &mut self.host_public);
                ui.input_text("Password", &mut self.host_password).build();
                ui.input_text("World Seed", &mut self.host_seed).build();
                ui.separator();

                let addr = format!("127.0.0.1:{}", self.host_port);
                let addr_clone = addr.clone();
                if ui.button("Start Server") {
                    log::info!("[MainMenu] Starting server on port {}", self.host_port);
                    connect_callback(&addr_clone);
                }
                ui.same_line();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::ServerBrowser;
                }
            });
    }

    fn draw_editor_menu(&mut self, ui: &mut Ui) {
        let alpha = self.submenu_alpha;
        ui.window("Editor")
            .size([400.0, 280.0], Condition::Appearing)
            .build(|| {
                ui.text_colored(
                    [VIVID_ORANGE[0], VIVID_ORANGE[1], VIVID_ORANGE[2], alpha],
                    "Scene Editor",
                );
                ui.separator();

                if ui.button("New Scene") {
                    self.visible = false;
                }
                if ui.button("Load Project") {}
                if ui.button("Open Recent") {}
                ui.separator();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::None;
                }
            });
    }

    fn draw_mods_menu(&mut self, ui: &mut Ui) {
        let alpha = self.submenu_alpha;
        ui.window("Mod Loader")
            .size([500.0, 400.0], Condition::Appearing)
            .build(|| {
                ui.text_colored(
                    [VIVID_ORANGE[0], VIVID_ORANGE[1], VIVID_ORANGE[2], alpha],
                    "Installed Mods",
                );
                ui.separator();

                for (i, m) in self.installed_mods.iter_mut().enumerate() {
                    ui.checkbox(&m.name, &mut m.enabled);
                    ui.same_line();
                    if ui.button(format!("Unload##{}", i)) {
                        m.enabled = false;
                    }
                }

                ui.separator();
                if ui.button("Load .cu File") {}
                ui.same_line();
                if ui.button("Mod Workshop") {}
                ui.separator();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::None;
                }
            });
    }

    fn draw_settings(&mut self, ui: &mut Ui) {
        let alpha = self.submenu_alpha;
        ui.window("Settings")
            .size([450.0, 400.0], Condition::Appearing)
            .build(|| {
                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Graphics",
                );
                ui.separator();
                ui.checkbox("VSync", &mut self.settings_vsync);
                ui.slider(
                    "Resolution Scale",
                    50,
                    200,
                    &mut self.settings_resolution_scale,
                );
                ui.separator();

                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Audio",
                );
                ui.separator();
                ui.slider("Master Volume", 0, 100, &mut self.settings_master_volume);
                ui.separator();

                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Network",
                );
                ui.separator();
                ui.checkbox("NAT Punchthrough", &mut self.settings_nat_punch);
                ui.separator();

                ui.text_colored(
                    [PATINA_GREEN[0], PATINA_GREEN[1], PATINA_GREEN[2], alpha],
                    "Controls",
                );
                ui.separator();
                ui.text("WASD - Move  |  Shift - Sprint");
                ui.text("Space - Jump  |  Mouse - Look");
                ui.text("Click - Capture  |  ~ - Console");
                ui.separator();
                if ui.button("Back") {
                    self.current_submenu = SubMenu::None;
                }

            });
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }
    pub fn hide(&mut self) {
        self.visible = false;
    }
    pub fn show(&mut self) {
        self.visible = true;
    }
}

impl Default for MainMenu {
    fn default() -> Self {
        Self::new()
    }
}
