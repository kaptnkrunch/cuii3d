//! Server creation UI layer — Quick Host, Server Browser, Server Status.
//!
//! Implements the SECTION 22 spec:
//!
//! **Quick Host**
//! ```text
//! Map: [▼]  Mode: [▼]  Factions: [▼]
//! [▶ QUICK HOST]  [Advanced Options...]
//! ```
//!
//! **Server Browser**
//! ```text
//! SERVER NAME │ MODE │ PLAYERS │ PING │ REGION
//! ★ Copper Rebels │ TDM  │  8/16  │ 24ms │ NA
//! ```
//!
//! **Server Status**
//! ```text
//! ● RUNNING │ Uptime │ Players: 8/16
//! CPU/RAM/Net gauges, player list, console
//! ```

use serde::{Deserialize, Serialize};
use std::time::Duration;

// ── Game mode / map / faction enums ──────────────────────────────────────────

/// Available multiplayer game modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    TeamDeathmatch,
    Domination,
    Extraction,
    FreeForAll,
    Chaos,
}

impl GameMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::TeamDeathmatch => "TDM",
            Self::Domination     => "DOM",
            Self::Extraction     => "EXT",
            Self::FreeForAll     => "FFA",
            Self::Chaos          => "CHAOS",
        }
    }

    pub fn all() -> &'static [GameMode] {
        &[
            Self::TeamDeathmatch,
            Self::Domination,
            Self::Extraction,
            Self::FreeForAll,
            Self::Chaos,
        ]
    }
}

/// Playable map identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapId(pub String);

impl MapId {
    pub fn builtin() -> Vec<MapId> {
        ["copper_wastes", "iron_spire", "shadow_delta", "lattice_nexus"]
            .iter()
            .map(|s| MapId(s.to_string()))
            .collect()
    }
}

/// Faction filter for server creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactionFilter {
    All,
    StormguardOnly,
    IroncladOnly,
    ShadowtechOnly,
}

impl FactionFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All            => "All Factions",
            Self::StormguardOnly => "Stormguard",
            Self::IroncladOnly   => "Ironclad",
            Self::ShadowtechOnly => "Shadowtech",
        }
    }
}

// ── QuickHostConfig ───────────────────────────────────────────────────────────

/// Parameters collected by the Quick Host UI before starting the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickHostConfig {
    pub server_name: String,
    pub map:         MapId,
    pub mode:        GameMode,
    pub factions:    FactionFilter,
    pub max_players: u8,
    pub port:        u16,
    pub region:      Region,
    pub password:    Option<String>,
}

impl Default for QuickHostConfig {
    fn default() -> Self {
        Self {
            server_name: "Cuii3D Server".into(),
            map:         MapId("copper_wastes".into()),
            mode:        GameMode::TeamDeathmatch,
            factions:    FactionFilter::All,
            // 16 players is the sweet spot for the default mode; can scale to 256.
            max_players: 16,
            port:        7777,
            region:      Region::Auto,
            password:    None,
        }
    }
}

/// Geographic region hint used by the server browser and relay selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Region {
    Auto,
    NorthAmerica,
    Europe,
    AsiaPacific,
    SouthAmerica,
}

impl Region {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto          => "Auto",
            Self::NorthAmerica  => "NA",
            Self::Europe        => "EU",
            Self::AsiaPacific   => "APAC",
            Self::SouthAmerica  => "SA",
        }
    }
}

// ── ServerBrowser ─────────────────────────────────────────────────────────────

/// A single entry in the server browser list.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserEntry {
    pub name:        String,
    pub mode:        GameMode,
    pub map:         MapId,
    pub players:     u8,
    pub max_players: u8,
    /// Round-trip time in milliseconds; `None` = not yet measured.
    pub ping_ms:     Option<u32>,
    pub region:      Region,
    /// Server address for direct connection.
    pub address:     std::net::SocketAddr,
    pub has_password: bool,
    pub starred:     bool,
}

/// Sortable column for the server browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserSort {
    Name,
    Mode,
    Players,
    Ping,
    Region,
}

/// In-memory server browser state.
pub struct Browser {
    entries:     Vec<BrowserEntry>,
    sort:        BrowserSort,
    sort_asc:    bool,
    filter_text: String,
}

impl Browser {
    pub fn new() -> Self {
        Self {
            entries:     Vec::new(),
            sort:        BrowserSort::Ping,
            sort_asc:    true,
            filter_text: String::new(),
        }
    }

    /// Replace the full entry list (e.g. after a LAN discovery scan).
    pub fn set_entries(&mut self, entries: Vec<BrowserEntry>) {
        self.entries = entries;
    }

    /// Merge in new entries without duplicates (matched by address).
    pub fn merge(&mut self, incoming: Vec<BrowserEntry>) {
        for entry in incoming {
            if let Some(existing) = self.entries.iter_mut().find(|e| e.address == entry.address) {
                *existing = entry;
            } else {
                self.entries.push(entry);
            }
        }
    }

    pub fn set_sort(&mut self, col: BrowserSort) {
        if self.sort == col {
            self.sort_asc = !self.sort_asc;
        } else {
            self.sort = col;
            self.sort_asc = true;
        }
    }

    pub fn set_filter(&mut self, text: impl Into<String>) {
        self.filter_text = text.into().to_lowercase();
    }

    /// Return filtered and sorted entries without cloning (indices only).
    pub fn visible(&self) -> Vec<&BrowserEntry> {
        let mut result: Vec<&BrowserEntry> = self
            .entries
            .iter()
            .filter(|e| {
                self.filter_text.is_empty()
                    || e.name.to_lowercase().contains(&self.filter_text)
                    || e.map.0.to_lowercase().contains(&self.filter_text)
            })
            .collect();

        result.sort_by(|a, b| {
            let ord = match self.sort {
                BrowserSort::Name    => a.name.cmp(&b.name),
                BrowserSort::Mode    => a.mode.label().cmp(b.mode.label()),
                BrowserSort::Players => a.players.cmp(&b.players),
                BrowserSort::Ping    => a.ping_ms.unwrap_or(u32::MAX).cmp(&b.ping_ms.unwrap_or(u32::MAX)),
                BrowserSort::Region  => a.region.label().cmp(b.region.label()),
            };
            if self.sort_asc { ord } else { ord.reverse() }
        });

        result
    }

    pub fn toggle_star(&mut self, addr: std::net::SocketAddr) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.address == addr) {
            e.starred = !e.starred;
        }
    }
}

impl Default for Browser {
    fn default() -> Self { Self::new() }
}

// ── ServerStatus ──────────────────────────────────────────────────────────────

/// Live status of a running server instance (Section 22.4).
#[derive(Debug, Clone)]
pub struct ServerStatus {
    pub state:       RunState,
    pub name:        String,
    pub map:         MapId,
    pub mode:        GameMode,
    pub player_count: u8,
    pub max_players: u8,
    pub uptime:      Duration,
    pub cpu_pct:     f32,
    /// Resident memory in megabytes.
    pub mem_mb:      f32,
    /// Outbound bandwidth in KB/s.
    pub net_kbps_out: f32,
    /// Inbound bandwidth in KB/s.
    pub net_kbps_in:  f32,
    pub players:     Vec<PlayerSlot>,
    pub log_lines:   Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Stopped,
    Starting,
    Running,
    Stopping,
}

impl RunState {
    pub fn indicator(self) -> &'static str {
        match self {
            Self::Stopped  => "○",
            Self::Starting => "◌",
            Self::Running  => "●",
            Self::Stopping => "◉",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Stopped  => "STOPPED",
            Self::Starting => "STARTING",
            Self::Running  => "RUNNING",
            Self::Stopping => "STOPPING",
        }
    }
}

/// A connected player slot in the status panel.
#[derive(Debug, Clone)]
pub struct PlayerSlot {
    pub id:      u32,
    pub name:    String,
    pub ping_ms: u32,
    pub faction: String,
}

impl ServerStatus {
    pub fn new(config: &QuickHostConfig) -> Self {
        Self {
            state:        RunState::Stopped,
            name:         config.server_name.clone(),
            map:          config.map.clone(),
            mode:         config.mode,
            player_count: 0,
            max_players:  config.max_players,
            uptime:       Duration::ZERO,
            cpu_pct:      0.0,
            mem_mb:       0.0,
            net_kbps_out: 0.0,
            net_kbps_in:  0.0,
            players:      Vec::new(),
            log_lines:    Vec::new(),
        }
    }

    pub fn log(&mut self, line: impl Into<String>) {
        self.log_lines.push(line.into());
        // Keep the last 512 lines to bound memory.
        if self.log_lines.len() > 512 {
            self.log_lines.drain(0..64);
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{} {} │ {} │ {}/{} players │ up {:?}",
            self.state.indicator(),
            self.state.label(),
            self.map.0,
            self.player_count,
            self.max_players,
            self.uptime,
        )
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::SocketAddr;

    fn dummy_entry(name: &str, ping: u32, players: u8) -> BrowserEntry {
        BrowserEntry {
            name:        name.to_string(),
            mode:        GameMode::TeamDeathmatch,
            map:         MapId("copper_wastes".into()),
            players,
            max_players: 16,
            ping_ms:     Some(ping),
            region:      Region::NorthAmerica,
            address:     format!("127.0.0.1:{}", 7000 + players as u16).parse().unwrap(),
            has_password: false,
            starred:     false,
        }
    }

    #[test]
    fn browser_sort_by_ping() {
        let mut b = Browser::new();
        b.set_entries(vec![
            dummy_entry("Slow",  200, 4),
            dummy_entry("Fast",   12, 8),
            dummy_entry("Mid",    80, 2),
        ]);
        b.set_sort(BrowserSort::Ping);
        let v = b.visible();
        assert_eq!(v[0].ping_ms, Some(12));
        assert_eq!(v[2].ping_ms, Some(200));
    }

    #[test]
    fn browser_filter_by_name() {
        let mut b = Browser::new();
        b.set_entries(vec![
            dummy_entry("Copper Rebels", 20, 8),
            dummy_entry("Iron Citadel",  40, 4),
        ]);
        b.set_filter("copper");
        assert_eq!(b.visible().len(), 1);
        assert_eq!(b.visible()[0].name, "Copper Rebels");
    }

    #[test]
    fn browser_star_toggle() {
        let mut b = Browser::new();
        let entry = dummy_entry("Star Server", 15, 6);
        let addr = entry.address;
        b.set_entries(vec![entry]);
        b.toggle_star(addr);
        assert!(b.entries[0].starred);
        b.toggle_star(addr);
        assert!(!b.entries[0].starred);
    }

    #[test]
    fn server_status_summary() {
        let cfg = QuickHostConfig::default();
        let mut status = ServerStatus::new(&cfg);
        status.state = RunState::Running;
        status.player_count = 8;
        let s = status.summary();
        assert!(s.contains("RUNNING"));
        assert!(s.contains("8/16"));
    }

    #[test]
    fn game_mode_labels() {
        assert_eq!(GameMode::TeamDeathmatch.label(), "TDM");
        assert_eq!(GameMode::Chaos.label(), "CHAOS");
    }
}
