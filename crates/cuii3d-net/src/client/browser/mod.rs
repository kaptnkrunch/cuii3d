use imgui::Ui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct ServerEntry {
    pub address: String,
    pub name: String,
    pub mode: GameMode,
    pub region: Region,
    pub players: u32,
    pub max_players: u32,
    pub ping: u32,
    pub is_lan: bool,
    pub is_embedded: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum GameMode {
    TeamDeathmatch,
    FreeForAll,
    CaptureTheFlag,
    SearchAndDestroy,
    Unknown,
}

impl Default for GameMode {
    fn default() -> Self {
        GameMode::Unknown
    }
}

impl std::fmt::Display for GameMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameMode::TeamDeathmatch => write!(f, "Team Deathmatch"),
            GameMode::FreeForAll => write!(f, "Free For All"),
            GameMode::CaptureTheFlag => write!(f, "Capture The Flag"),
            GameMode::SearchAndDestroy => write!(f, "Search & Destroy"),
            GameMode::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Region {
    NA,
    EU,
    AS,
    OC,
    SA,
    Unknown,
}

impl Default for Region {
    fn default() -> Self {
        Region::Unknown
    }
}

impl std::fmt::Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Region::NA => write!(f, "NA"),
            Region::EU => write!(f, "EU"),
            Region::AS => write!(f, "AS"),
            Region::OC => write!(f, "OC"),
            Region::SA => write!(f, "SA"),
            Region::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ServerFilters {
    pub region: Option<Region>,
    pub mode: Option<GameMode>,
    pub min_players: Option<u32>,
    pub max_players: Option<u32>,
    pub max_ping: Option<u32>,
}

/// Decentralized Server Browser
/// Supports:
/// - LAN discovery (UDP broadcast)
/// - Manual IP:port add
/// - Self-hosted games
/// - Optional online sync (future decentralized list)
pub struct ServerBrowser {
    pub servers: HashMap<String, ServerEntry>,
    pub selected: Option<String>,
    pub manual_ip: String,
    pub filters: ServerFilters,
}

impl ServerBrowser {
    pub fn new() -> Self {
        Self {
            servers: HashMap::new(),
            selected: None,
            manual_ip: String::new(),
            filters: ServerFilters::default(),
        }
    }

    pub fn refresh_lan(&mut self) {
        // Trigger UDP broadcast discovery (handled in discovery module)
         crate::client::discovery::broadcast_discovery();
    }

    pub fn filtered_servers(&self) -> Vec<&ServerEntry> {
        self.servers
            .values()
            .filter(|s| {
                if let Some(r) = &self.filters.region {
                    if &s.region != r {
                        return false;
                    }
                }
                if let Some(m) = &self.filters.mode {
                    if &s.mode != m {
                        return false;
                    }
                }
                if let Some(min) = self.filters.min_players {
                    if s.players < min {
                        return false;
                    }
                }
                if let Some(max) = self.filters.max_players {
                    if s.players > max {
                        return false;
                    }
                }
                if let Some(ping) = self.filters.max_ping {
                    if s.ping > ping {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub fn set_filter_region(&mut self, region: Option<Region>) {
        self.filters.region = region;
    }

    pub fn set_filter_mode(&mut self, mode: Option<GameMode>) {
        self.filters.mode = mode;
    }

    pub fn set_filter_max_ping(&mut self, ping: Option<u32>) {
        self.filters.max_ping = ping;
    }

    pub fn clear_filters(&mut self) {
        self.filters = ServerFilters::default();
    }

    pub fn add_manual(&mut self) {
        if !self.manual_ip.is_empty() {
            let entry = ServerEntry {
                address: self.manual_ip.clone(),
                name: "Manual Server".to_string(),
                mode: GameMode::default(),
                region: Region::default(),
                players: 0,
                max_players: 8,
                ping: 999,
                is_lan: false,
                is_embedded: false,
            };
            self.servers.insert(self.manual_ip.clone(), entry);
            self.manual_ip.clear();
        }
    }

    pub fn ui(&mut self, ui: &Ui) {
        ui.window("Server Browser")
            .size([620.0, 420.0], imgui::Condition::FirstUseEver)
            .build(|| {
                ui.text("Local / LAN Servers");
                ui.separator();

                for (addr, server) in &self.servers {
                    let label = format!(
                        "{} | {} | {}/{} players | ping: {}ms",
                        server.name, server.mode, server.players, server.max_players, server.ping
                    );
                    if ui.selectable(&label) {
                        self.selected = Some(addr.clone());
                    }
                }

                ui.separator();
                ui.text("Add Server");
                ui.input_text("IP:Port", &mut self.manual_ip).build();
                if ui.button("Add Manual Server") {
                    self.add_manual();
                }

                ui.separator();
                if ui.button("Refresh LAN") {
                    self.refresh_lan();
                }

                ui.same_line();
                if ui.button("Host New Game (Self)") {
                    // Trigger embedded server + connect to self
                }

                if let Some(_selected) = &self.selected {
                    if ui.button("Join Selected Server") {
                        // Connect logic in GameState
                    }
                }
            });
    }
}
