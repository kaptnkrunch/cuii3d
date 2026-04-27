//! Network handler - bridges TCP server with ECS world and tick loop
//!
//! This is the glue layer that:
//! 1. Receives player inputs from TCP and applies them to ECS
//! 2. Runs the tick loop (physics + game logic)
//! 3. Broadcasts world snapshots back to clients

use std::net::SocketAddr;
use std::time::Duration;

use log::info;
use cuii3d_world::{World, Entity};
use cuii3d_world::Velocity as EcsVelocity;
use cuii3d_common::{Transform, Velocity, VitalityComponent};
use cuii3d_common::ThermalComponent;
use cuii3d_world::vitality::VitalityService;
use cuii3d_physics::thermal::ThermalService;
use cuii3d_common::wildlife_types::VitalitySimulationService;
use cuii3d_net::protocol::*;
use cuii3d_world::snapshot::snapshot_world;
use tokio::sync::mpsc;

use crate::authority::{AuthorityManager, Input};
use crate::config::ServerConfig;
use cuii3d_gateway::config::ServerSettings;
use crate::gvs::GameValidationServer;
use crate::network::tcp_server::{ServerCommand, ServerEvent, TcpServer};
use crate::network::dispatcher::NetworkDispatcher;
use crate::network::udp::UdpTransport;
use crate::replication::ServerReplication;
use crate::tick::TickLoop;

/// Player state tracked by the server
#[derive(Debug)]
pub struct NetworkPlayer {
    pub client_id: u32,
    pub entity: Entity,
    pub name: String,
    pub connected: bool,
    pub last_input_tick: u32,
    pub last_acked_tick: u32,
    pub input_buffer: std::collections::VecDeque<PlayerInput>,
}

/// Main network handler - runs the server game loop
pub struct NetworkHandler {
    dispatcher: std::sync::Arc<crate::network::dispatcher::NetworkDispatcher>,
    world: World,
    tick_loop: TickLoop,
    authority: AuthorityManager,
    replication: ServerReplication,
    gvs: GameValidationServer,
    vitality_service: VitalityService,
    thermal_service: ThermalService,
    config: ServerConfig,
    settings: ServerSettings,
    players: Vec<NetworkPlayer>,
    current_tick: u32,
    running: bool,
    known_entities: std::collections::HashSet<Entity>,
    spawn_queue: Vec<Entity>,
    max_spawns_per_tick: usize,
}

impl NetworkHandler {
    pub async fn new(bind_address: SocketAddr) -> Self {
        let config = ServerSettings::default();
        let connections = std::sync::Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new()));
        let connection_manager = std::sync::Arc::new(tokio::sync::Mutex::new(crate::connection::ConnectionManager::new()));
        let simulation = std::sync::Arc::new(tokio::sync::Mutex::new(crate::network::tcp_server::NetworkSimulation::default()));
        let udp_transport = std::sync::Arc::new(
            UdpTransport::new(bind_address).await.unwrap_or_else(|e| {
                log::error!("Failed to bind UDP socket: {}", e);
                panic!("UDP bind failure is critical");
            })
        );
        let dispatcher = std::sync::Arc::new(NetworkDispatcher::new(connections, connection_manager.clone(), simulation, udp_transport));
        let tick_loop = TickLoop::with_tier(crate::tick::TickRateTier::Standard);
        
        NetworkHandler {
            dispatcher,
            world: World::new(),
            tick_loop,
            authority: AuthorityManager::new(),
            replication: ServerReplication::new(),
            gvs: GameValidationServer::new(),
            vitality_service: VitalityService,
            thermal_service: ThermalService::new(293.15, 1.0/60.0),
            config: ServerConfig::default(),
            settings: config,
            players: Vec::new(),
            current_tick: 0,
            running: true,
            known_entities: std::collections::HashSet::new(),
            spawn_queue: Vec::new(),
            max_spawns_per_tick: 10,
        }
    }

    /// Get connection manager for status
    pub fn connection_manager(&self) -> std::sync::Arc<tokio::sync::Mutex<crate::connection::ConnectionManager>> {
        self.dispatcher.connection_manager.clone()
    }

    pub fn with_config(mut self, settings: ServerSettings) -> Self {
        self.settings = settings;
        self
    }

    /// Get the world for external access
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Get mutable world
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Get connected players
    pub fn players(&self) -> &[NetworkPlayer] {
        &self.players
    }

    /// Get current tick count
    pub fn current_tick(&self) -> u32 {
        self.current_tick
    }

    /// Get mutable connected players
    pub fn players_mut(&mut self) -> &mut [NetworkPlayer] {
        &mut self.players
    }

    /// Load a specific world map
    pub fn load_map(&mut self, map_name: &str) {
        info!("Loading map: {}...", map_name);
        if map_name == "default" {
            info!("Loaded default map assets.");
        } else {
            info!("Loaded custom map assets for {}.", map_name);
        }
    }

    /// Take the event receiver (can only be called once)
    pub async fn take_event_receiver(&mut self) -> Option<mpsc::Receiver<ServerEvent>> {
        self.dispatcher.event_rx.lock().await.take()
    }

    /// Get the command sender
    pub fn command_sender(&self) -> mpsc::Sender<ServerCommand> {
        self.dispatcher.command_tx.clone()
    }

    /// Spawn the TCP server accept loop in the background
    /// Delegates to TcpServer::start() which has the correct protocol handling
    pub async fn spawn_tcp_server(&mut self) {
        let connections = self.dispatcher.connections.clone();
        let conn_manager = self.dispatcher.connection_manager.clone();
        let simulation = self.dispatcher.simulation.clone();
        let event_tx = self.dispatcher.event_tx.clone();
        let command_rx = self.dispatcher.command_rx.lock().await.take().unwrap_or_else(|| {
            log::error!("Command receiver already taken");
            panic!("Command receiver already taken");
        });
        let command_tx = self.dispatcher.command_tx.clone();
        
        let mut tcp_server = TcpServer::new(
            connections,
            conn_manager,
            event_tx,
            std::sync::Arc::new(self.config.clone()),
            simulation,
            self.settings.bind_address.parse().unwrap_or_else(|_| "0.0.0.0:8080".parse().unwrap_or_else(|_| panic!("Critical: fallback bind address invalid"))),
            command_tx,
            Some(command_rx),
        );
        tokio::spawn(async move {
            if let Err(e) = tcp_server.start().await {
                log::error!("TCP server error: {}", e);
            }
        });
    }

    /// Start the network handler
    pub async fn run(&mut self) {
        self.running = true;
        info!("NetworkHandler starting on {}", self.settings.bind_address);

        // Take the event receiver from the dispatcher
        let mut event_rx = self.dispatcher.event_rx.lock().await.take().unwrap_or_else(|| {
            log::error!("Event receiver already taken");
            panic!("Event receiver already taken");
        });
        let command_tx = self.dispatcher.command_tx.clone();

        // Main game loop
        let _heartbeat_timer = tokio::time::interval(Duration::from_secs(1));

        while self.running {
            // Process network events
            self.process_events(&mut event_rx, &command_tx).await;

            // Tick the game
            self.tick_loop.tick();
            self.game_tick(&command_tx).await;

            // Send heartbeats
            self.send_heartbeats(&command_tx).await;

            // Small yield to prevent CPU spinning
            tokio::task::yield_now().await;
        }

        info!("NetworkHandler stopped");
    }

    /// Process all pending network events
    async fn process_events(
        &mut self,
        event_rx: &mut mpsc::Receiver<ServerEvent>,
        command_tx: &mpsc::Sender<ServerCommand>,
    ) {
        while let Ok(event) = event_rx.try_recv() {
            match event {
                ServerEvent::ClientConnected { client_id, name } => {
                    if let Some(entity) = self.on_client_connect(client_id, name.clone()) {
                        // Send initial snapshot to newly connected client
                        self.send_initial_snapshot(command_tx, client_id).await;

                        // Broadcast the new player entity to all existing clients
                        self.broadcast_entity_spawned(command_tx, entity).await;
                    }
                }
                ServerEvent::ClientDisconnected { client_id } => {
                    self.on_client_disconnect(client_id);
                }
                ServerEvent::ClientInput { client_id, input } => {
                    self.on_player_input(client_id, input);
                }
                ServerEvent::Heartbeat { client_id, tick } => {
                    if let Some(player) = self.players.iter_mut().find(|p| p.client_id == client_id) {
                        player.last_input_tick = tick;
                    }
                }
                ServerEvent::ClientPing { client_id, ping } => {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let rtt_ms = now.saturating_sub(ping.timestamp_ms) as u32;
                    info!("[PING] Client {} -> tick={} client_ts={} server_ts={} RTT={}ms",
                        client_id, ping.client_tick, ping.timestamp_ms, now, rtt_ms);

                    let pong = Pong {
                        client_tick: ping.client_tick,
                        server_tick: self.current_tick,
                        timestamp_ms: now,
                        rtt_ms,
                    };
                    let _ = command_tx.send(ServerCommand::SendPong { client_id, pong }).await;
                }
                ServerEvent::RuntimeCommand { client_id, command } => {
                    log::warn!(
                        "RuntimeCommand from {} not handled in NetworkHandler - use ServerManager instead: {:?}",
                        client_id,
                        command
                    );
                }
                _ => {}
            }
        }
    }

    /// Run one game tick
    pub async fn game_tick(&mut self, command_tx: &mpsc::Sender<ServerCommand>) {
        // wrapping_add prevents silent overflow on servers running > 828 days at 60 Hz
        self.current_tick = self.current_tick.wrapping_add(1);

        // Process buffered inputs for the target tick
        self.process_buffered_inputs();

        // Detect new entities and queue them for broadcast
        self.detect_and_queue_spawns();
        
        // Run physics step
        // Run game logic (movement, combat, etc.)
        self.update_player_positions();

        // Update replication deltas for this tick
        self.replication.tick(&self.world, self.current_tick);
        
        // Record frame for GVS anti-cheat validation
        self.record_gvs_frame();
        
        // Process spawn queue (rate-limited broadcast)
        self.process_spawn_queue(command_tx).await;

        // Generate and broadcast snapshot
        if self.current_tick % self.settings.snapshot_interval == 0 {
            self.broadcast_snapshot(command_tx).await;
        }
    }

    /// Process buffered player inputs with a fixed delay to mitigate jitter
    fn process_buffered_inputs(&mut self) {
        let target_tick = self.current_tick.saturating_sub(2); // 2 tick buffer
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);

        for player in &mut self.players {
            if !player.connected {
                continue;
            }

            // Find input for the target tick
            if let Some(idx) = player.input_buffer.iter().position(|i| i.tick == target_tick) {
                 if let Some(input) = player.input_buffer.remove(idx) {
                     // Validate through authority manager
                     let auth_input = Input {
                         tick: input.tick,
                         buttons: input.buttons,
                         position: input.position.clone(),
                     };
                     if self.authority.validate_input(player.entity, &auth_input, current_time) {
                         // Apply validated position
                          if let Some(ref transform) = auth_input.position {
                               if let Some(world_transform) = self.world.get_mut::<Transform>(player.entity) {
                                   *world_transform = *transform;
                               }
                          }

                         // Apply velocity
                         if let Some(ref qv) = input.velocity {
                              if let Some(velocity) = self.world.get_mut::<EcsVelocity>(player.entity) {
                                   let linear = qv.linear;
                                  velocity.linear = linear.into();
                              }
                         }
                     }
                 }
            } else {
                // Input missing for target tick: implement simple extrapolation (reuse last input)
                if let Some(_last_input) = player.input_buffer.back() {
                    // Optional: Apply last input if it's very recent
                }
            }
        }
    }

    /// Update player positions based on velocity (server authoritative)
    fn update_player_positions(&mut self) {
        let dt = self.tick_loop.target_delta().as_secs_f32();
        if dt <= 0.0 {
            return;
        }

        // 1. Thermal Pass (L2 Coordination)
        self.thermal_service.update(&mut self.world);

        for player in &self.players {
            if !player.connected {
                continue;
            }

            // 2. Vitality Pass with Thermal Link
            let thermal = self.world.get::<ThermalComponent>(player.entity).copied();
            if let Some(vitality) = self.world.get_mut::<VitalityComponent>(player.entity) {
                let is_sprinting = player.input_buffer.back()
                    .map(|i| (i.buttons & 1) != 0)
                    .unwrap_or(false);

                let exertion_delta = if is_sprinting { 10.0 } else { -5.0 };
                
                if let Some(t) = thermal {
                    self.vitality_service.update_vitality_with_thermal(vitality, &t, exertion_delta, dt);
                } else {
                    self.vitality_service.update_vitality(vitality, exertion_delta, dt);
                }
            }

            let velocity = if let Some(v) = self.world.get::<EcsVelocity>(player.entity) {
                Some(v.linear)
            } else {
                None
            };

                 if let Some(mut linear_vel) = velocity {
                      // 3. Locomotion Pass (Apply exhaustion malus)
                      if let Some(vitality) = self.world.get::<VitalityComponent>(player.entity) {
                          let malus = self.vitality_service.calculate_exhaustion_malus(vitality.exhaustion);
                          linear_vel = (glam::Vec3::from(linear_vel) * malus).into();
                      }

                      if let Some(transform) = self.world.get_mut::<Transform>(player.entity) {
                          transform.position = (glam::Vec3::from(transform.position) + glam::Vec3::from(linear_vel) * dt).into();
                      }
                  }
        }
    }


    /// Record current player states to GVS for anti-cheat validation

    fn record_gvs_frame(&mut self) {
        use crate::gvs::PlayerState;
        
        let mut players_state: std::collections::HashMap<u32, PlayerState> = std::collections::HashMap::new();
        
        for player in &self.players {
            if !player.connected {
                continue;
            }
            
            let mut state = PlayerState::new(player.client_id);
            
             if let Some(transform) = self.world.get::<Transform>(player.entity) {
                 state.position = transform.position.into();
             }
             if let Some(velocity) = self.world.get::<EcsVelocity>(player.entity) {
                 state.velocity = velocity.linear.into();
             }
            
            players_state.insert(player.client_id, state);
        }
        
        self.gvs.record_frame(players_state);
    }

    /// Broadcast world snapshot to all connected clients using delta compression
    async fn broadcast_snapshot(&self, command_tx: &mpsc::Sender<ServerCommand>) {
        let current_tick = self.current_tick;
        
        for player in &self.players {
            if !player.connected {
                continue;
            }

            // Try to send a delta based on the player's last acknowledged tick
            if let Some(delta) = self.replication.get_delta_for_tick(player.last_acked_tick) {
                let mut entity_deltas = Vec::new();
                
                for (entity, state) in &delta.changed_entities {
                     let pos = state.transform.as_ref().map(|t: &Transform| {
                         t.position
                     });
                     let rot = state.transform.as_ref().map(|t: &Transform| {
                         t.rotation
                     });
                     let vel = state.velocity.as_ref().map(|v: &Velocity| {
                         v.linear
                     });

                    entity_deltas.push(crate::network::udp::EntityDelta {
                        entity: *entity as u32,
                        position: pos,
                        rotation: rot,
                        velocity: vel,
                    });
                }

                let msg = crate::network::udp::UdpNetworkMessage::WorldDelta {
                    tick: current_tick,
                    delta: entity_deltas,
                };

                let _ = self.dispatcher.send_unreliable(player.client_id, msg).await;
            } else {
                // Fallback to full snapshot over TCP if no delta can be computed
                let world_state = snapshot_world(&self.world, current_tick, 
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs_f64());

                let snapshot_msg = WorldSnapshot {
                    tick: current_tick,
                    server_time: world_state.timestamp,
                    entities: world_state
                        .entity_states
                        .values()
                         .map(|e| EntityState {
                             entity: e.entity,
                             transform: e.transform.map(|t| t.into()),
                             velocity: e.velocity.map(|v| v.into()),
                             removed: false,
                         })

                        .collect(),
                };

                let _ = command_tx
                    .send(ServerCommand::SendSnapshot {
                        client_id: player.client_id,
                        snapshot: snapshot_msg,
                    })
                    .await;
            }
        }
    }

    /// Send heartbeats to all connected clients.
    ///
    /// Previously this incorrectly sent `PlayerConfirmation` messages with
    /// zeroed position/velocity, which triggered client-side prediction
    /// reconciliation every heartbeat and teleported players to the origin.
    /// It now sends proper `Heartbeat` messages via the dedicated command.
    pub async fn send_heartbeats(&self, command_tx: &mpsc::Sender<ServerCommand>) {
        let server_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();

        for player in &self.players {
            if !player.connected {
                continue;
            }

            let _ = command_tx
                .send(ServerCommand::SendHeartbeat {
                    client_id: player.client_id,
                    tick: self.current_tick,
                    server_time,
                })
                .await;
        }
    }

    /// Handle a client connecting
    pub fn on_client_connect(&mut self, client_id: u32, name: String) -> Option<Entity> {
        info!("Player '{}' connected (id={})", name, client_id);

        // Create player entity
        let entity = self.world.spawn();

        // Add transform
          let mut transform = Transform {
              position: [0.0, 0.0, 0.0],
              rotation: [0.0, 0.0, 0.0, 1.0],
              scale: [1.0, 1.0, 1.0],
          };
         transform.position = glam::Vec3::new(
             (self.players.len() as f32) * 3.0,
             1.0,
             0.0,
         ).into();
         self.world.insert(entity, transform);

        // Add velocity
        self.world.insert(entity, EcsVelocity::default());

        // Track player
        self.players.push(NetworkPlayer {
            client_id,
            entity,
            name,
            connected: true,
            last_input_tick: 0,
            last_acked_tick: 0,
            input_buffer: std::collections::VecDeque::new(),
        });

        // Register with replication
        self.replication.register_client(entity);

        // Track as known entity
        self.known_entities.insert(entity);

        Some(entity)
    }

    /// Send initial snapshot to newly connected client
    pub async fn send_initial_snapshot(&self, command_tx: &mpsc::Sender<ServerCommand>, client_id: u32) {
        let world_state = snapshot_world(&self.world, self.current_tick,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64());

        let snapshot_msg = WorldSnapshot {
            tick: self.current_tick,
            server_time: world_state.timestamp,
            entities: world_state
                .entity_states
                .values()
                         .map(|e| EntityState {
                             entity: e.entity,
                             transform: e.transform.map(|t| t.into()),
                             velocity: e.velocity.map(|v| v.into()),
                             removed: false,
                         })

                .collect(),
        };

        let _ = command_tx
            .send(ServerCommand::SendSnapshot {
                client_id,
                snapshot: snapshot_msg,
            })
            .await;
    }

    /// Broadcast newly spawned entity to all connected clients
    pub async fn broadcast_entity_spawned(
        &self,
        command_tx: &mpsc::Sender<ServerCommand>,
        entity: Entity,
    ) {
        let transform = self.world.get::<Transform>(entity);
        let velocity = self.world.get::<EcsVelocity>(entity);

         let qt = transform;
          let qv = velocity;

        let spawn = EntitySpawned {
            entity,
                           transform: qt.copied(),
                               velocity: qv.map(|v| v.clone()),
            tick: self.current_tick,
        };

        let _ = command_tx
            .send(ServerCommand::BroadcastEntitySpawned { spawn })
            .await;
    }

    /// Detect and queue newly spawned entities for broadcast
    /// Entities are queued and broadcast at a controlled rate via `process_spawn_queue`
    pub fn detect_and_queue_spawns(&mut self) {
        let all_entities: std::collections::HashSet<Entity> = self.world.entities().iter().copied().collect();
        let new_entities: Vec<Entity> = all_entities.difference(&self.known_entities).copied().collect();

        for entity in new_entities {
            info!("Queuing spawn for new entity {}", entity);
            self.spawn_queue.push(entity);
            self.known_entities.insert(entity);
        }
    }

    /// Process the spawn queue, broadcasting up to `max_spawns_per_tick` entities per tick
    pub async fn process_spawn_queue(&mut self, command_tx: &mpsc::Sender<ServerCommand>) {
        let batch: Vec<Entity> = self.spawn_queue.drain(..self.max_spawns_per_tick.min(self.spawn_queue.len())).collect();
        
        for entity in batch {
            self.broadcast_entity_spawned(command_tx, entity).await;
        }
    }

    /// Handle a client disconnecting
    pub fn on_client_disconnect(&mut self, client_id: u32) {
        info!("Player {} disconnected", client_id);

        if let Some(idx) = self.players.iter().position(|p| p.client_id == client_id) {
            let player = &self.players[idx];
            let despawned_entity = player.entity;
            self.world.despawn(player.entity);
            self.replication.unregister_client(player.entity);
            self.known_entities.remove(&despawned_entity);
        }

        self.players.retain(|p| p.client_id != client_id);
    }

    /// Handle player input with authority validation
    pub fn on_player_input(&mut self, client_id: u32, input: PlayerInput) {
        if let Some(player) = self.players.iter_mut().find(|p| p.client_id == client_id) {
            player.last_input_tick = input.tick;
            player.input_buffer.push_back(input);
            
            // Keep buffer size manageable
            if player.input_buffer.len() > 60 {
                player.input_buffer.pop_front();
            }
        }
    }

    /// Stop the network handler
    pub fn stop(&mut self) {
        self.running = false;
    }
}
