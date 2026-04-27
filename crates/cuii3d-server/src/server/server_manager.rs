//! Server Manager - wraps NetworkHandler with CLI, status display, and admin commands

use std::io::{self, BufRead, Write};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use futures::FutureExt;
use log::{error, info};
use crate::network::handler::NetworkHandler;
use crate::network::tcp_server::{ServerEvent, ServerCommand as TcpServerCommand};
use cuii3d_gateway::config::ServerSettings;
use crate::runtime_control::RuntimeController;
use crate::lobby::Lobby;
use tokio::sync::mpsc;

/// Server statistics
#[derive(Debug, Default)]
pub struct ServerStats {
    pub uptime: Duration,
    pub total_ticks: u32,
    pub total_players_joined: u32,
    pub total_players_left: u32,
    pub peak_players: u32,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub avg_tick_ms: f32,
}

/// Commands from CLI to server
#[derive(Debug, Clone)]
pub enum ServerCommand {
    Status,
    ListPlayers,
    SetTickRate(u32),
    SetGravity(f32),
    KickPlayer(u32),
    BroadcastMessage(String),
    Shutdown,
    Help,
}

/// Server manager - wraps NetworkHandler with CLI and status display
pub struct ServerManager {
    handler: Option<NetworkHandler>,
    config: ServerSettings,
    stats: ServerStats,
    running: bool,
    start_time: Instant,
    runtime_control: RuntimeController,
    lobby: Lobby,
    starting_timer: Option<Instant>,
}

impl ServerManager {
    pub fn new(config: ServerSettings) -> Self {
        Self {
            handler: None,
            config,
            stats: ServerStats::default(),
            running: false,
            start_time: Instant::now(),
            runtime_control: RuntimeController::new(),
            lobby: Lobby::new(),
            starting_timer: None,
        }
    }

    /// Initialize the server (creates NetworkHandler and starts TCP listener)
    pub async fn init(&mut self) -> Result<(), String> {
        info!("Initializing server on {}...", self.config.bind_address);

        let bind_addr: SocketAddr = self.config.bind_address.parse().unwrap_or_else(|_| {
            "0.0.0.0:8080".parse().unwrap_or_else(|_| panic!("Critical error: fallback bind address '0.0.0.0:8080' is invalid"))
        });

        let mut handler = NetworkHandler::new(bind_addr).await;

        // Apply config
        handler = handler.with_config(self.config.clone());

        self.handler = Some(handler);
        self.start_time = Instant::now();
        self.running = true;

        // Load the specified map
        if let Some(handler) = self.handler.as_mut() {
            handler.load_map(&self.config.map);
        }

        info!("Server initialized successfully");
        Ok(())
    }

    /// Run the main server loop with CLI
    pub async fn run(&mut self) {
        if self.handler.is_none() {
            error!("Server not initialized. Call init() first.");
            return;
        }

        info!("Server running. Type 'help' for commands.");
        self.print_banner();

        // Set up stdin reader in a separate thread (not tokio, because stdin.lock() is not Send)
        let (cli_tx, mut cli_rx) = mpsc::channel::<String>(32);
        std::thread::spawn(move || {
            let stdin = io::stdin();
            let mut line = String::new();
            loop {
                line.clear();
                match stdin.lock().read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        let trimmed = line.trim().to_string();
                        if !trimmed.is_empty() {
                            let _ = cli_tx.blocking_send(trimmed);
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        let mut heartbeat_interval =
            tokio::time::interval(Duration::from_secs(self.config.heartbeat_interval_secs.into()));
        let mut status_interval = tokio::time::interval(Duration::from_secs(5));
            let tick_duration = Duration::from_secs_f32(1.0 / (self.config.tick_rate as u32) as f32);
            let mut tick_counter: u32 = 0;

        let handler = match self.handler.as_mut() {
            Some(h) => h,
            None => {
                error!("Server handler missing in run()");
                return;
            }
        };
        let mut event_rx = match handler.take_event_receiver().await {
            Some(rx) => rx,
            None => {
                error!("Event receiver already taken");
                return;
            }
        };
        let command_tx = handler.command_sender();

        // Spawn TCP server
        handler.spawn_tcp_server().await;

        loop {
                tokio::select! {
                    // CLI commands
                    res = cli_rx.recv() => {
                        match res {
                            Some(cmd_line) => self.handle_cli_command(&cmd_line, &command_tx).await,
                            None => break,
                        }
                    }

                    // Network events
                    res = event_rx.recv() => {
                        match res {
                            Some(event) => self.handle_network_event(event, &command_tx).await,
                            None => break,
                        }
                    }

                    // Game tick
                    _ = tokio::time::sleep(tick_duration) => {
                        // Handle lobby starting countdown
                        if self.lobby.state() == cuii3d_net::protocol::LobbyState::Starting {
                            if self.starting_timer.is_none() {
                                self.starting_timer = Some(Instant::now());
                                info!("Game starting in 5 seconds...");
                            }

                            if let Some(start_time) = self.starting_timer {
                                if start_time.elapsed() >= Duration::from_secs(5) {
                                    info!("Game starting now!");
                                    self.lobby.transition_to_game();
                                    self.starting_timer = None;
                                    
                                    self.broadcast_lobby_update(&command_tx).await;
                                }
                            }
                        }

                        if !self.running || !self.lobby.is_in_game() {
                            continue;
                        }

                        let tick_start = Instant::now();
                        tick_counter += 1;
                        self.stats.total_ticks += 1;

                        if let Some(handler) = self.handler.as_mut() {
                            handler.game_tick(&command_tx).await;
                        }

                        let tick_ms = tick_start.elapsed().as_secs_f32() * 1000.0;
                        self.stats.avg_tick_ms = self.stats.avg_tick_ms * 0.95 + tick_ms * 0.05;

                        if tick_counter % 60 == 0 {
                            let players = self.handler.as_ref().map(|h| h.players().len()).unwrap_or(0);
                            let entities = self.handler.as_ref().map(|h| h.world().entity_count()).unwrap_or(0);
                            info!("[Tick {}] Players: {}, Entities: {}, Avg tick: {:.2}ms",
                                tick_counter, players, entities, self.stats.avg_tick_ms);
                        }
                    }

                    // Heartbeat
                    _ = heartbeat_interval.tick() => {
                        if let Some(handler) = self.handler.as_mut() {
                            handler.send_heartbeats(&command_tx).await;
                        }
                    }

                    // Status display
                    _ = status_interval.tick() => {
                        self.print_status();
                    }
                }
        }
    }

    async fn handle_network_event(&mut self, event: ServerEvent, command_tx: &mpsc::Sender<TcpServerCommand>) {
        match event {
            ServerEvent::ClientConnected { client_id, name } => {
                info!(">>> Player '{}' connected (id={})", name, client_id);
                self.lobby.add_player(client_id, name.clone());
                self.broadcast_lobby_update(&command_tx).await;

                if let Some(handler) = self.handler.as_mut() {
                    if let Some(entity) = handler.on_client_connect(client_id, name.clone()) {
                        handler.send_initial_snapshot(command_tx, client_id).await;
                        handler.broadcast_entity_spawned(command_tx, entity).await;
                    }
                    
                    // Send server metadata to the newly connected client
                    use cuii3d_net::protocol::{ServerInfo, MessageType};
                     let info = ServerInfo {
                         server_name: self.config.server_name.clone(),
                         map: self.config.map.clone(),
                         mode: self.config.mode.clone(),
                         player_count: handler.players().len() as u32,
                         max_players: self.config.max_players,
                     };
                    
                    let info_msg = bincode::serialize(&info).unwrap_or_default();
                    let mut framed = Vec::with_capacity(info_msg.len() + 5);
                    let _ = framed.write_all(&MessageType::ServerInfo.id().to_le_bytes());
                    let _ = framed.write_all(&(info_msg.len() as u32).to_le_bytes());
                    let _ = framed.write_all(&info_msg);
                    
                    let _ = send_to_raw_client(command_tx, client_id, &framed).await;

                    self.stats.total_players_joined += 1;
                    let current = handler.players().len() as u32;
                    if current > self.stats.peak_players {
                        self.stats.peak_players = current;
                    }
                    info!("    Connected players: {}", handler.players().len());
                    info!("    World entities: {}", handler.world().entity_count());
                }
            }
            ServerEvent::ClientDisconnected { client_id } => {
                self.lobby.remove_player(client_id);
                self.broadcast_lobby_update(&command_tx).await;

                if let Some(handler) = self.handler.as_mut() {
                    handler.on_client_disconnect(client_id);
                    self.stats.total_players_left += 1;
                }
                info!("<<< Player {} disconnected", client_id);
                if let Some(handler) = self.handler.as_ref() {
                    info!("    Connected players: {}", handler.players().len());
                }
            }
            ServerEvent::ClientInput { client_id, input } => {
                if let Some(handler) = self.handler.as_mut() {
                    handler.on_player_input(client_id, input);
                }
            }
            ServerEvent::Heartbeat { client_id, tick } => {
                if let Some(handler) = self.handler.as_mut() {
                    let player_idx = handler.players().iter().position(|p| p.client_id == client_id);
                    if let Some(idx) = player_idx {
                        handler.players_mut()[idx].last_input_tick = tick;
                    }
                }
            }
            ServerEvent::ClientPing { client_id, ping } => {
                if let Some(handler) = self.handler.as_mut() {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let rtt_ms = now.saturating_sub(ping.timestamp_ms) as u32;
                    info!("[PING] Client {} -> tick={} client_ts={} server_ts={} RTT={}ms",
                        client_id, ping.client_tick, ping.timestamp_ms, now, rtt_ms);

                    use cuii3d_net::protocol::Pong;
                    use crate::network::tcp_server::ServerCommand as TcpServerCommand;
                    let pong = Pong {
                        client_tick: ping.client_tick,
                        server_tick: handler.current_tick(),
                        timestamp_ms: now,
                        rtt_ms,
                    };
                    let _ = command_tx.send(TcpServerCommand::SendPong { client_id, pong }).await;
                }
            }
            ServerEvent::RuntimeCommand { client_id, command } => {
                info!("[RUNTIME] Client {} issued command: {:?}", client_id, command);
                use cuii3d_net::protocol::RuntimeResponse;
                
                let response = match command {
                    cuii3d_net::protocol::RuntimeCommand::SetTimeScale { scale } => {
                        match self.runtime_control.set_time_scale(scale).await {
                            Ok(s) => RuntimeResponse::Success { message: format!("Time scale set to {}", s) },
                            Err(e) => RuntimeResponse::Error { message: e.to_string() },
                        }
                    }
                    cuii3d_net::protocol::RuntimeCommand::SetGravity { gravity } => {
                        self.runtime_control.set_gravity(gravity).await;
                        RuntimeResponse::Success { message: format!("Gravity set to {} m/s²", gravity) }
                    }
                    cuii3d_net::protocol::RuntimeCommand::SetSpawnRate { multiplier } => {
                        match self.runtime_control.set_spawn_rate(multiplier).await {
                            Ok(r) => RuntimeResponse::Success { message: format!("Spawn rate set to {}x", r) },
                            Err(e) => RuntimeResponse::Error { message: e.to_string() },
                        }
                    }
                    cuii3d_net::protocol::RuntimeCommand::KickPlayer { client_id: target_id } => {
                        if let Some(handler) = self.handler.as_mut() {
                            handler.on_client_disconnect(target_id);
                        }
                        let _ = self.runtime_control.kick_player(target_id).await;
                        RuntimeResponse::Success { message: format!("Player {} kicked", target_id) }
                    }
                    cuii3d_net::protocol::RuntimeCommand::BanPlayer { client_id: target_id, reason } => {
                        if let Some(handler) = self.handler.as_mut() {
                            handler.on_client_disconnect(target_id);
                        }
                        match reason {
                            Some(r) => self.runtime_control.ban_player_with_reason(target_id, &r).await,
                            None => self.runtime_control.ban_player(target_id).await,
                        }
                        RuntimeResponse::Success { message: format!("Player {} banned", target_id) }
                    }
                    cuii3d_net::protocol::RuntimeCommand::UnbanPlayer { client_id: target_id } => {
                        let _ = self.runtime_control.unban_player(target_id).await;
                        RuntimeResponse::Success { message: format!("Player {} unbanned", target_id) }
                    }
                    cuii3d_net::protocol::RuntimeCommand::Broadcast { message } => {
                        info!("Broadcast from client {}: {}", client_id, message);
                        RuntimeResponse::Success { message: format!("Broadcast sent: {}", message) }
                    }
                };
                
                let msg = crate::network::tcp_server::NetworkMessage::RuntimeResponse(response);
                let data = match bincode::serialize(&msg) {
                    Ok(d) => d,
                    Err(e) => {
                        error!("Failed to serialize RuntimeResponse: {}", e);
                        return;
                    }
                };
                let _ = send_to_raw_client(command_tx, client_id, &data).await;
            }
            ServerEvent::PlayerReady { client_id, ready } => {
                info!("[LOBBY] Player {} ready status: {}", client_id, ready);
                self.lobby.set_ready(client_id, ready);
                self.broadcast_lobby_update(&command_tx).await;
            }
            ServerEvent::StartGame { client_id } => {
                info!("[LOBBY] Player {} requested to start game", client_id);
                     match self.lobby.start_game(client_id) {
                         Ok(_) => {
                             info!("Game starting!");
                             self.broadcast_lobby_update(&command_tx).await;
                         }
                         Err(e) => {

                        error!("Failed to start game: {}", e);
                    }
                }
            }
        }
    }

    async fn handle_cli_command(&mut self, line: &str, _command_tx: &mpsc::Sender<TcpServerCommand>) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            return;
        }

        match parts[0].to_lowercase().as_str() {
            "status" | "stats" => {
                self.print_status();
            }
            "config" => {
                self.print_config();
            }
            "list" | "players" => {
                if let Some(handler) = self.handler.as_ref() {
                    let players = handler.players();
                    if players.is_empty() {
                        info!("  No players connected.");
                    } else {
                        info!("  Connected players ({}):", players.len());
                        for p in players {
                                let entity = handler.world().get::<cuii3d_world::Transform>(p.entity);

                            let pos = entity.map(|t| format!("({:.1}, {:.1}, {:.1})", t.position[0], t.position[1], t.position[2])).unwrap_or_else(|| "unknown".to_string());
                            info!("    [{}] {} - Entity {} at {}", p.client_id, p.name, p.entity, pos);
                        }
                    }
                }
            }
            "tick" => {
                if parts.len() > 1 {
                    if let Ok(rate) = parts[1].parse::<u32>() {
                        if (10..=240).contains(&rate) {
                            self.config.tick_rate = match rate {
                                30 => cuii3d_gateway::config::TickRate::Slow,
                                128 => cuii3d_gateway::config::TickRate::Fast,
                                _ => cuii3d_gateway::config::TickRate::Standard,
                            };
                            info!("  Tick rate set to {} Hz", rate);
                            info!("Tick rate changed to {} Hz", rate);
                        } else {
                            info!("  Tick rate must be between 10 and 240 Hz");
                        }
                    } else {
                        info!("  Invalid tick rate: {}", parts[1]);
                    }
                } else {
                    info!("  Current tick rate: {:?} Hz", self.config.tick_rate);
                }
            }
            "kick" => {
                if parts.len() > 1 {
                    if let Ok(client_id) = parts[1].parse::<u32>() {
                        info!("Kicking player {}", client_id);
                        if let Some(handler) = self.handler.as_mut() {
                            handler.on_client_disconnect(client_id);
                        }
                        let _ = self.runtime_control.kick_player(client_id).now_or_never();
                        info!("  Player {} kicked", client_id);
                    } else {
                        info!("  Invalid player ID: {}", parts[1]);
                    }
                } else {
                    info!("  Usage: kick <player_id>");
                }
            }
            "ban" => {
                if parts.len() > 1 {
                    if let Ok(client_id) = parts[1].parse::<u32>() {
                        let reason = if parts.len() > 2 { Some(parts[2..].join(" ")) } else { None };
                        let rt = self.runtime_control.clone();
                        let cid = client_id;
                        let msg = reason.clone();
                        tokio::spawn(async move {
                            if let Some(r) = msg {
                                rt.ban_player_with_reason(cid, &r).await;
                            } else {
                                rt.ban_player(cid).await;
                            }
                        });
                        if let Some(handler) = self.handler.as_mut() {
                            handler.on_client_disconnect(client_id);
                        }
                        if let Some(r) = reason {
                            info!("  Player {} banned: {}", client_id, r);
                        } else {
                            info!("  Player {} banned", client_id);
                        }
                    } else {
                        info!("  Invalid player ID: {}", parts[1]);
                    }
                } else {
                    info!("  Usage: ban <player_id> [reason]");
                }
            }
            "unban" => {
                if parts.len() > 1 {
                    if let Ok(client_id) = parts[1].parse::<u32>() {
                        let _ = self.runtime_control.unban_player(client_id).now_or_never();
                        info!("  Player {} unbanned", client_id);
                    } else {
                        info!("  Invalid player ID: {}", parts[1]);
                    }
                } else {
                    info!("  Usage: unban <player_id>");
                }
            }
            "bans" | "banlist" => {
                let banned = self.runtime_control.get_banned_players().now_or_never().unwrap_or_default();
                if banned.is_empty() {
                    info!("  No banned players.");
                } else {
                    info!("  Banned players ({}):", banned.len());
                    for &id in &banned {
                        let entry = self.runtime_control.get_ban_entry(id).now_or_never().unwrap_or_default();
                        if let Some(e) = entry {
                            let reason = e.reason.clone().unwrap_or_else(|| "No reason".to_string());
                            let expired = if e.is_expired() { " (expired)" } else { "" };
                            info!("    [{}] - {}{}", id, reason, expired);
                        } else {
                            info!("    [{}]", id);
                        }
                    }
                }
            }
            "timescale" | "time_scale" | "speed" => {
                if parts.len() > 1 {
                    if let Ok(scale) = parts[1].parse::<f32>() {
                        match self.runtime_control.set_time_scale(scale).now_or_never() {
                            Some(Ok(s)) => info!("  Time scale set to {}", s),
                            Some(Err(e)) => info!("  Error: {}", e),
                            None => info!("  Error: runtime control unavailable"),
                        }
                    } else {
                        info!("  Invalid time scale: {}", parts[1]);
                    }
                } else {
                    let scale = self.runtime_control.get_time_scale().now_or_never().unwrap_or(1.0);
                    info!("  Current time scale: {}", scale);
                }
            }
            "gravity" => {
                if parts.len() > 1 {
                    if let Ok(gravity) = parts[1].parse::<f32>() {
                        let g = self.runtime_control.set_gravity(gravity).now_or_never().unwrap_or(gravity);
                        info!("  Gravity set to {} m/s²", g);
                    } else {
                        info!("  Invalid gravity: {}", parts[1]);
                    }
                } else {
                    let gravity = self.runtime_control.get_gravity().now_or_never().unwrap_or(-9.81);
                    info!("  Current gravity: {} m/s²", gravity);
                }
            }
            "spawnrate" | "spawn_rate" => {
                if parts.len() > 1 {
                    if let Ok(rate) = parts[1].parse::<f32>() {
                        match self.runtime_control.set_spawn_rate(rate).now_or_never() {
                            Some(Ok(r)) => info!("  Spawn rate set to {}x", r),
                            Some(Err(e)) => info!("  Error: {}", e),
                            None => info!("  Error: runtime control unavailable"),
                        }
                    } else {
                        info!("  Invalid spawn rate: {}", parts[1]);
                    }
                } else {
                    let rate = self.runtime_control.get_spawn_rate().now_or_never().unwrap_or(1.0);
                    info!("  Current spawn rate: {}x", rate);
                }
            }
            "runtime" => {
                let config_lock = self.runtime_control.config().clone();
                let config_guard = config_lock.read().now_or_never();
                info!("");
                info!("┌─ Runtime Configuration ─────────────────────────┐");
                if let Some(config) = config_guard {
                    info!("│  Time Scale:     {:<6.2}                          │", config.time_scale);
                    info!("│  Gravity:        {:>7.2} m/s²                     │", config.gravity);
                    info!("│  Spawn Rate:     {:>6.2}x                          │", config.spawn_rate_multiplier);
                } else {
                    info!("│  Runtime control unavailable                    │");
                }
                info!("└──────────────────────────────────────────────────┘");
            }
            "msg" | "broadcast" => {
                if parts.len() > 1 {
                    let msg = parts[1..].join(" ");
                    info!("Broadcast: {}", msg);
                    info!("  Broadcast: {}", msg);
                } else {
                    info!("  Usage: msg <message>");
                }
            }
            "help" => {
                self.print_help();
            }
            "quit" | "exit" | "shutdown" | "stop" => {
                info!("  Shutting down server...");
                info!("Shutdown requested via CLI");
                self.running = false;
                std::process::exit(0);
            }
            "clear" => {
                print!("\x1B[2J\x1B[1;1H");
                let _ = io::stdout().flush();
                self.print_banner();
            }
            _ => {
                info!("  Unknown command: '{}'. Type 'help' for available commands.", parts[0]);
            }
        }
    }

    fn print_banner(&self) {
        let addr_str = format!("{}", self.config.bind_address);
        info!("");
        info!("╔══════════════════════════════════════════════════╗");
        info!("║         C U I I 3 D  Dedicated Server          ║");
        info!("╠══════════════════════════════════════════════════╣");
        info!("║  Configuration                                   ║");
        info!("╠══════════════════════════════════════════════════╣");
        info!("║  Bind Address:  {:<33} ║", addr_str);
        info!("║  Tick Rate:     {:?} Hz                       ║", self.config.tick_rate);
        info!("║  Snapshot Int:  {:<5} ticks                    ║", self.config.snapshot_interval);
        info!("║  Max Players:   {:<5}                           ║", self.config.max_players);
        info!("║  Heartbeat:     {:<5} sec                       ║", self.config.heartbeat_interval_secs);
        info!("╠══════════════════════════════════════════════════╣");
        info!("║  Protocol: TCP + bincode                         ║");
        info!("╚══════════════════════════════════════════════════╝");
        info!("");
        info!("Type 'help' for available commands.");
        info!("");
    }

    fn print_status(&self) {
        let uptime = self.start_time.elapsed();
        let hours = uptime.as_secs() / 3600;
        let minutes = (uptime.as_secs() % 3600) / 60;
        let seconds = uptime.as_secs() % 60;

        let (players, entities, bytes_sent, bytes_recv) = if let Some(h) = self.handler.as_ref() {
            (h.players().len(), h.world().entity_count(), self.stats.bytes_sent, self.stats.bytes_received)
        } else {
            (0, 0, 0, 0)
        };

        let sent_mb = bytes_sent as f64 / 1_048_576.0;
        let recv_mb = bytes_recv as f64 / 1_048_576.0;

        info!("");
        info!("┌─ Server Status ──────────────────────────────────┐");
        info!("│ Configuration                                        │");
        info!("├────────────────────────────────────────────────────┤");
        info!("│  Bind:        {:<38} │", self.config.bind_address);
        info!("│  Tick Rate:   {:?} Hz  Snapshot: {:<5} ticks   │", self.config.tick_rate, self.config.snapshot_interval);
        info!("│  Max Players: {:<5}    Heartbeat: {:<5} sec    │", self.config.max_players, self.config.heartbeat_interval_secs);
        info!("├────────────────────────────────────────────────────┤");
        info!("│ Runtime                                               │");
        info!("├────────────────────────────────────────────────────┤");
        info!("│  Uptime:      {:>2}:{:02}:{:02}                               │", hours, minutes, seconds);
        info!("│  Avg Tick:    {:.2}ms                              │", self.stats.avg_tick_ms);
        info!("│  Total Ticks: {:<33} │", self.stats.total_ticks);
        info!("├────────────────────────────────────────────────────┤");
        info!("│ Players                                             │");
        info!("├────────────────────────────────────────────────────┤");
        info!("│  Current:     {:<5} / {:<5}                       │", players, self.config.max_players);
        info!("│  Joined:      {:<5}  Left: {:<5}  Peak: {:<5}     │", self.stats.total_players_joined, self.stats.total_players_left, self.stats.peak_players);
        info!("├────────────────────────────────────────────────────┤");
        info!("│ World                                               │");
        info!("├────────────────────────────────────────────────────┤");
        info!("│  Entities:    {:<33} │", entities);
        info!("├────────────────────────────────────────────────────┤");
        info!("│ Bandwidth                                           │");
        info!("├────────────────────────────────────────────────────┤");
        info!("│  Sent:        {:>7.2} MB                             │", sent_mb);
        info!("│  Received:    {:>7.2} MB                             │", recv_mb);
        info!("└────────────────────────────────────────────────────┘");
        info!("> ");
                let _ = io::stdout().flush();
    }

    fn print_config(&self) {
        info!("");
        info!("╔═══════════════════════════════════════════════════════╗");
        info!("║              Server Configuration                     ║");
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Network                                               ║");
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Bind Address:       {:<30} ║", format!("{}", self.config.bind_address));
        info!("║  Protocol:           {:<30} ║", "TCP + bincode");
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Tick System                                          ║");
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Tick Rate:          {:?} Hz                       ║", self.config.tick_rate);
        info!("║  Tick Duration:       {:>6.2} ms                      ║", 1000.0 / (self.config.tick_rate as u32) as f32);
        info!("║  Snapshot Interval:   {:<5} ticks                    ║", self.config.snapshot_interval);
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Player Management                                    ║");
        info!("╠═══════════════════════════════════════════════════════╣");
        info!("║  Max Players:         {:<5}                            ║", self.config.max_players);
        info!("║  Heartbeat Interval:  {:<5} sec                       ║", self.config.heartbeat_interval_secs);
        info!("╚═══════════════════════════════════════════════════════╝");
        info!("");
    }

    fn print_help(&self) {
        info!("");
        info!("Available commands:");
        info!("  status          - Show server status");
        info!("  config          - Show server configuration");
        info!("  list / players  - List connected players");
        info!("  tick [rate]     - Show or set tick rate (10-240 Hz)");
        info!("  kick <id>       - Kick a player by ID");
        info!("  ban <id> [msg]  - Ban a player (optional reason)");
        info!("  unban <id>      - Unban a player");
        info!("  bans            - List banned players");
        info!("  timescale [n]   - Show or set time scale (0.0-10.0)");
        info!("  gravity [n]     - Show or set gravity (m/s²)");
        info!("  spawnrate [n]   - Show or set spawn rate multiplier");
        info!("  runtime         - Show runtime configuration");
        info!("  msg <message>   - Broadcast message to all players");
        info!("  clear           - Clear screen");
        info!("  help            - Show this help");
        info!("  quit / exit     - Shut down the server");
        info!("");
    }

    /// Get server stats
    pub fn stats(&self) -> &ServerStats {
        &self.stats
    }

    /// Get server config
    pub fn config(&self) -> &ServerSettings {
        &self.config
    }

    /// Broadcast the current lobby state to all connected clients.
    async fn broadcast_lobby_update(&mut self, command_tx: &mpsc::Sender<TcpServerCommand>) {
        let lobby_update = self.lobby.get_update();
        let _ = command_tx.send(TcpServerCommand::BroadcastLobbyUpdate { update: lobby_update }).await;
    }

    /// Check if server is running
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Get runtime controller for external access.
    pub fn runtime_control(&self) -> &RuntimeController {
        &self.runtime_control
    }
}

/// Send raw binary data to a specific client via TCP.
/// Used for sending serialized protocol messages that aren't part of ServerCommand.
async fn send_to_raw_client(
    command_tx: &mpsc::Sender<TcpServerCommand>,
    client_id: u32,
    data: &[u8],
) {
    if data.is_empty() {
        return;
    }

    use std::io::Write as IoWrite;
    let mut framed = Vec::with_capacity(data.len() + 4);
    let _ = framed.write_all(&(data.len() as u32).to_le_bytes());
    let _ = framed.write_all(data);
    
    let _ = command_tx.send(TcpServerCommand::SendRaw {
        client_id,
        data: framed,
    }).await;
}
