//! Server management interface for Cuii3D.
//!
//! Provides tools for monitoring server health, managing connected players,
//! and editing server configuration in real-time.
//!
//! Rust guideline compliant 2026-02-21

use crate::ui::style::{BRIGHT_CYAN, VIVID_ORANGE};
use imgui::{StyleColor, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ServerLog {
    pub level: LogLevel,
    pub message: String,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub struct ConnectedPlayer {
    pub id: u32,
    pub name: String,
    pub ping: u32,
}

#[derive(Debug, Clone)]
pub struct ServerStats {
    pub cpu_usage: f32,
    pub memory_usage: f32,
    pub uptime: String,
    pub current_players: u32,
    pub max_players: u32,
}

impl Default for ServerStats {
    fn default() -> Self {
        Self {
            cpu_usage: 0.0,
            memory_usage: 0.0,
            uptime: "00:00:00".to_string(),
            current_players: 0,
            max_players: 32,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub name: String,
    pub map: String,
    pub max_players: u32,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            name: "Cuii3D Dedicated Server".to_string(),
            map: "DefaultMap".to_string(),
            max_players: 32,
            port: 7777,
        }
    }
}

pub struct ServerUI {
    pub config: ServerConfig,
    pub stats: ServerStats,
    pub players: Vec<ConnectedPlayer>,
    pub logs: Vec<ServerLog>,
}

impl Default for ServerUI {
    fn default() -> Self {
        Self {
            config: ServerConfig::default(),
            stats: ServerStats::default(),
            players: Vec::new(),
            logs: Vec::new(),
        }
    }
}

impl ServerUI {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render(&mut self, ui: &Ui) {
        ui.window("Server Management")
            .position([100.0, 100.0], imgui::Condition::FirstUseEver)
            .size([600.0, 700.0], imgui::Condition::FirstUseEver)
            .build(|| {
                // Background is handled by theme, but we can use RICH_CHARCOAL for specific regions

                ui.text_colored(BRIGHT_CYAN, "DASHBOARD");
                ui.separator();

                ui.columns(2, "stats_grid", true);
                ui.text("CPU Usage");
                ui.next_column();
                ui.text(format!("{:.1}%", self.stats.cpu_usage));
                ui.next_column();

                ui.text("Memory Usage");
                ui.next_column();
                ui.text(format!("{:.1} MB", self.stats.memory_usage));
                ui.next_column();

                ui.text("Uptime");
                ui.next_column();
                ui.text(&self.stats.uptime);
                ui.next_column();

                ui.text("Players");
                ui.next_column();
                ui.text(format!(
                    "{}/{}",
                    self.stats.current_players, self.stats.max_players
                ));
                ui.columns(1, "", false);

                ui.spacing();
                ui.separator();
                ui.spacing();

                ui.text_colored(BRIGHT_CYAN, "PLAYER MANAGEMENT");
                ui.separator();

                ui.columns(4, "players_grid", true);
                ui.text("ID");
                ui.next_column();
                ui.text("Player");
                ui.next_column();
                ui.text("Ping");
                ui.next_column();
                ui.text("Actions");
                ui.next_column();

                for player in &self.players {
                    ui.text(player.id.to_string());
                    ui.next_column();

                    let _c = ui.push_style_color(StyleColor::Text, BRIGHT_CYAN);
                    ui.text(&player.name);
                    ui.next_column();

                    ui.text(format!("{}ms", player.ping));
                    ui.next_column();

                    if ui.button(format!("Kick##{}", player.id)) {
                        // Action handled by backend
                    }
                    ui.same_line();
                    let _b = ui.push_style_color(StyleColor::Button, VIVID_ORANGE);
                    if ui.button(format!("Ban##{}", player.id)) {
                        // Action handled by backend
                    }
                    ui.next_column();
                }
                ui.columns(1, "", false);

                ui.spacing();
                ui.separator();
                ui.spacing();

                ui.text_colored(BRIGHT_CYAN, "LIVE LOGS");
                ui.separator();

                ui.child_window("logs_region")
                    .size([0.0, 200.0])
                    .border(true)
                    .build(|| {
                        for log in &self.logs {
                            let color = match log.level {
                                LogLevel::Info => BRIGHT_CYAN,
                                LogLevel::Warning => VIVID_ORANGE,
                                LogLevel::Error => [1.0, 0.0, 0.0, 1.0],
                            };
                            let _c = ui.push_style_color(StyleColor::Text, color);
                            ui.text(format!(
                                "[{}] {}: {}",
                                log.timestamp,
                                format!("{:?}", log.level),
                                log.message
                            ));
                        }
                    });

                ui.spacing();
                ui.separator();
                ui.spacing();

                ui.text_colored(BRIGHT_CYAN, "CONFIGURATION");
                ui.separator();

                let mut name = self.config.name.clone();
                if ui.input_text("Server Name", &mut name).build() {
                    self.config.name = name;
                }

                let mut map = self.config.map.clone();
                if ui.input_text("Map", &mut map).build() {
                    self.config.map = map;
                }

                let mut max_players = self.config.max_players as i32;
                if ui.input_int("Max Players", &mut max_players).build() {
                    self.config.max_players = max_players.max(1) as u32;
                }

                let mut port = self.config.port as i32;
                if ui.input_int("Port", &mut port).build() {
                    self.config.port = port.max(1) as u16;
                }
            });
    }
}
