//! Network Test GUI - ImGui panel for multiplayer testing
//!
//! Provides:
//! - Connection panel (address, connect/disconnect, status)
//! - Player list (connected players with ping)
//! - Entity spawn sync (spawn entities that replicate to all clients)
//! - Network stats (packets sent/received, bandwidth, tick rate)
//! - Network stats (packets sent/received, bandwidth, tick rate)

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::time::Instant;

use imgui;
use cuii3d_render::Transform;
use cuii3d_world::Entity;
use cuii3d_world::World;
use cuii3d_net::protocol::*;

use cuii3d_net::client::tcp_client::{ClientCommand, ClientEvent};
use tokio::sync::mpsc;

/// Connected player info
#[derive(Debug, Clone)]
pub struct NetworkPlayerInfo {
    pub id: u32,
    pub name: String,
    pub ping_ms: u32,
    pub entity: Option<Entity>,
}

/// Network statistics
#[derive(Debug, Clone, Default)]
pub struct NetworkStats {
    pub connected: bool,
    pub server_address: String,
    pub player_id: u32,
    pub tick_rate: u32,
    pub packets_sent: u32,
    pub packets_received: u32,
    pub bytes_sent: u32,
    pub bytes_received: u32,
    pub current_tick: u32,
    pub last_snapshot_tick: u32,
    pub latency_ms: u32,
    pub entity_count: usize,
}

/// Network test GUI panel
pub struct NetworkTestGui {
    pub show: bool,
    server_address: String,
    player_name: String,
    connecting: bool,
    disconnecting: bool,
    status_message: String,
    players: Vec<NetworkPlayerInfo>,
    pub stats: NetworkStats,
    last_heartbeat: Instant,
    heartbeat_tick: u32,
    command_tx: Option<mpsc::Sender<ClientCommand>>,
    spawn_position: [f32; 3],
    spawn_type: usize,
    entity_counter: u32,
    /// Maps server entity IDs to local client entity IDs
    entity_map: HashMap<u32, u32>,
    last_rtt_ms: u32,
    last_server_tick: u32,
    last_ping: Instant,
}

impl NetworkTestGui {
    pub fn new() -> Self {
        Self {
            show: true,
            server_address: "127.0.0.1:7777".to_string(),
            player_name: "Player".to_string(),
            connecting: false,
            disconnecting: false,
            status_message: "Disconnected".to_string(),
            players: Vec::new(),
            stats: NetworkStats::default(),
            last_heartbeat: Instant::now(),
            heartbeat_tick: 0,
            command_tx: None,
            spawn_position: [0.0, 1.0, 0.0],
            spawn_type: 0,
            entity_counter: 0,
            entity_map: HashMap::new(),
            last_rtt_ms: 0,
            last_server_tick: 0,
            last_ping: Instant::now(),
        }
    }

    /// Set the command sender for network communication
    pub fn set_command_sender(&mut self, tx: mpsc::Sender<ClientCommand>) {
        self.command_tx = Some(tx);
    }

    /// Set the default server address
    pub fn with_server_address(mut self, addr: &str) -> Self {
        self.server_address = addr.to_string();
        self
    }

    /// Get current network statistics
    pub fn get_stats(&self) -> NetworkStats {
        self.stats.clone()
    }

    /// Process network events from the TCP client
    pub fn process_event(&mut self, event: ClientEvent) {
        match event {
            ClientEvent::Connected {
                player_id,
                tick_rate,
            } => {
                self.connecting = false;
                self.status_message = format!("Connected (id={}, tick={})", player_id, tick_rate);
                self.stats.connected = true;
                self.stats.player_id = player_id;
                self.stats.tick_rate = tick_rate;
                self.last_heartbeat = Instant::now();

                // Add self to player list
                self.players.push(NetworkPlayerInfo {
                    id: player_id,
                    name: self.player_name.clone(),
                    ping_ms: 0,
                    entity: None,
                });
            }
            ClientEvent::Disconnected { reason } => {
                self.connecting = false;
                self.disconnecting = false;
                self.status_message = format!("Disconnected: {}", reason);
                self.stats.connected = false;
                self.players.clear();
                self.entity_map.clear();
            }
            ClientEvent::Snapshot { snapshot } => {
                self.stats.last_snapshot_tick = snapshot.tick;
                self.stats.current_tick = snapshot.tick;

                // Track which server entities we've seen this frame
                let mut seen: HashSet<u32> = HashSet::new();

                // Apply snapshot to world
                for entity_state in &snapshot.entities {
                    if entity_state.removed {
                        continue;
                    }

                    seen.insert(entity_state.entity);

                    // Get or create local entity for this server entity
                    self.entity_map.entry(entity_state.entity).or_insert(0);

                    // Transform update should be handled by the simulation thread
                }

                // Remove entities that are no longer in the snapshot
                let to_remove: Vec<u32> = self
                    .entity_map
                    .keys()
                    .filter(|&server_id| !seen.contains(server_id))
                    .copied()
                    .collect();
                for server_id in to_remove {
                    self.entity_map.remove(&server_id);
                }

                self.stats.entity_count = self.entity_map.len();
                self.stats.packets_received += 1;
                self.stats.bytes_received += std::mem::size_of::<WorldSnapshot>() as u32;
            }
            ClientEvent::EntityUpdate { update } => {
                self.stats.packets_received += 1;
                self.stats.bytes_received += update.components.len() as u32;
            }
            ClientEvent::Confirmation { confirmation } => {
                self.stats.current_tick = confirmation.tick;
            }
            ClientEvent::Heartbeat {
                tick,
                server_time: _,
            } => {
                self.stats.current_tick = tick;
                self.stats.packets_received += 1;
            }
            ClientEvent::Pong {
                rtt_ms,
                server_tick,
            } => {
                self.last_rtt_ms = rtt_ms;
                self.last_server_tick = server_tick;
                self.stats.latency_ms = rtt_ms;
                self.stats.packets_received += 1;
                log::info!("[PONG] RTT={}ms server_tick={}", rtt_ms, server_tick);
            }
            ClientEvent::LobbyUpdate { update } => {
                self.stats.packets_received += 1;
                log::info!("[Network] Lobby update received: {:?}", update);
            }
            ClientEvent::EntitySpawned { spawn } => {
                self.stats.packets_received += 1;
                self.stats.bytes_received += std::mem::size_of::<EntitySpawned>() as u32;
                
                self.entity_map.entry(spawn.entity).or_insert(0);
                
                // Transform update should be handled by the simulation thread
            }
            ClientEvent::EntityDespawned { despawn } => {
                self.stats.packets_received += 1;
                self.entity_map.remove(&despawn.entity);
            }
        }
    }

    /// Update - called each frame for heartbeat and ping sending
    pub fn update(&mut self) {
        if self.stats.connected {
            // Heartbeat every second
            if self.last_heartbeat.elapsed().as_secs() >= 1 {
                self.heartbeat_tick += 1;
                if let Some(ref tx) = self.command_tx {
                    let _ = tx.try_send(ClientCommand::SendHeartbeat {
                        tick: self.heartbeat_tick,
                    });
                    self.stats.packets_sent += 1;
                    self.stats.bytes_sent += std::mem::size_of::<Heartbeat>() as u32;
                }
                self.last_heartbeat = Instant::now();
            }

            // Ping every 2 seconds
            if self.last_ping.elapsed().as_secs() >= 2 {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64;
                if let Some(ref tx) = self.command_tx {
                    let ping = Ping {
                        client_tick: self.stats.current_tick,
                        timestamp_ms: now,
                    };
                    log::info!(
                        "[PING] Sending ping tick={} ts={}",
                        self.stats.current_tick, now
                    );
                    let _ = tx.try_send(ClientCommand::SendPing { ping });
                    self.stats.packets_sent += 1;
                }
                self.last_ping = Instant::now();
            }
        }
    }

    /// Render the network test GUI
    pub fn render(&mut self, ui: &imgui::Ui) {
        if !self.show {
            return;
        }
        
        ui.window("Network Test")
            .position([10.0, 120.0], imgui::Condition::FirstUseEver)
            .size([380.0, 520.0], imgui::Condition::FirstUseEver)
            .build(|| {
                self.render_connection_panel(ui);
                ui.separator();
                self.render_player_list(ui);
                ui.separator();
                self.render_entity_spawner(ui);
                ui.separator();
                self.render_network_stats(ui);
            });
    }

    fn render_connection_panel(&mut self, ui: &imgui::Ui) {
        ui.text("Connection");

        // Server address
        let mut addr_buf = self.server_address.clone();
        if ui.input_text("Server", &mut addr_buf).build() {
            self.server_address = addr_buf;
        }

        // Player name
        let mut name_buf = self.player_name.clone();
        if ui.input_text("Name", &mut name_buf).build() {
            self.player_name = name_buf;
        }

        // Connect/Disconnect button
        if self.stats.connected {
            if ui.button("Disconnect") {
                self.disconnecting = true;
                self.status_message = "Disconnecting...".to_string();
                if let Some(ref tx) = self.command_tx {
                    let _ = tx.try_send(ClientCommand::Disconnect);
                }
            }
        } else {
            let label = if self.connecting {
                "Connecting..."
            } else {
                "Connect"
            };
            if !self.connecting && ui.button(label) {
                if let Ok(addr) = self.server_address.parse::<SocketAddr>() {
                    self.connecting = true;
                    self.status_message = "Connecting...".to_string();
                    if let Some(ref tx) = self.command_tx {
                        let _ = tx.try_send(ClientCommand::Connect {
                            address: addr,
                            name: self.player_name.clone(),
                        });
                    }
                } else {
                    self.status_message = "Invalid address (use 127.0.0.1:7777)".to_string();
                }
            }
        }

        // Status
        let status_color = if self.stats.connected {
            [0.2, 0.8, 0.2, 1.0]
        } else if self.connecting {
            [0.8, 0.8, 0.2, 1.0]
        } else {
            [0.8, 0.2, 0.2, 1.0]
        };
        let _token = ui.push_style_color(imgui::StyleColor::Text, status_color);
        ui.text(&self.status_message);
    }

    fn render_player_list(&mut self, ui: &imgui::Ui) {
        ui.text(&format!("Players ({})", self.players.len()));
        
        if self.players.is_empty() {
            ui.text_colored([0.5, 0.5, 0.5, 1.0], "No players connected");
        } else {
            for player in &self.players {
                // Player entities are handled by the simulation thread
                ui.text(&format!(
                    "  {} (id={}, ping={}ms)",
                    player.name, player.id, player.ping_ms
                ));
            }
        }
    }

    fn render_entity_spawner(&mut self, ui: &imgui::Ui) {
        ui.text("Remote Entity Spawner");
        ui.text_colored([0.5, 0.7, 1.0, 1.0], "Spawned entities sync to all clients");
        
        // Position
        ui.input_float3("Position", &mut self.spawn_position)
            .build();
        
        // Entity type
        let types = ["Cube", "Sphere", "Capsule", "Cylinder", "Point Light"];
        ui.combo_simple_string("Type", &mut self.spawn_type, &types);
        
        // Spawn button
        if self.stats.connected && ui.button("Spawn Entity") {
            self.spawn_entity();
        }
        
        if !self.stats.connected {
            ui.text_colored([0.5, 0.5, 0.5, 1.0], "(Connect to server to spawn)");
        }
    }

    fn spawn_entity(&mut self) {
        self.entity_counter += 1;
        
        // No local spawn - send request to server
        if let Some(ref tx) = self.command_tx {
            let update = EntityUpdate {
                entity: self.entity_counter,
                components: vec![self.entity_counter as u8],
                tick: self.heartbeat_tick,
            };
            let _ = tx.try_send(ClientCommand::SendEntityUpdate {
                client_id: self.stats.player_id,
                update,
            });
            self.stats.packets_sent += 1;
        }
    }

    fn render_network_stats(&mut self, ui: &imgui::Ui) {
        ui.text("Network Statistics");

        ui.text(&format!(
            "  Connected: {}",
            if self.stats.connected { "Yes" } else { "No" }
        ));
        ui.text(&format!("  Server: {}", self.stats.server_address));
        ui.text(&format!("  Player ID: {}", self.stats.player_id));
        ui.text(&format!("  Tick Rate: {} Hz", self.stats.tick_rate));
        ui.text(&format!("  Current Tick: {}", self.stats.current_tick));
        ui.text(&format!(
            "  Last Snapshot: Tick {}",
            self.stats.last_snapshot_tick
        ));
        ui.text(&format!("  Latency: {} ms", self.stats.latency_ms));
        ui.text(&format!("  Packets Sent: {}", self.stats.packets_sent));
        ui.text(&format!(
            "  Packets Received: {}",
            self.stats.packets_received
        ));
        ui.text(&format!("  Bytes Sent: {}", self.stats.bytes_sent));
        ui.text(&format!("  Bytes Received: {}", self.stats.bytes_received));
        ui.text(&format!("  Remote Entities: {}", self.stats.entity_count));
    }
}

impl Default for NetworkTestGui {
    fn default() -> Self {
        Self::new()
    }
}
