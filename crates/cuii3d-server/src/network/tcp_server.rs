//! TCP Server - accepts connections and routes messages
//!
//! Simple protocol: length-prefixed bincode messages over TCP.
//! Each message: [u32 length][bincode bytes]

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use log::{error, info, warn};
pub use cuii3d_net::protocol::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::sync::{mpsc, Mutex};

use crate::connection::{ConnectionManager, ConnectionState};

#[derive(Debug, Clone)]
pub struct NetworkSimulation {
    pub latency_ms: u64,
    pub jitter_ms: u64,
    pub packet_loss_rate: f32, // 0.0 to 1.0
}

impl Default for NetworkSimulation {
    fn default() -> Self {
        Self {
            latency_ms: 0,
            jitter_ms: 0,
            packet_loss_rate: 0.0,
        }
    }
}

/// Events from network layer to game layer
#[derive(Debug, Clone)]
pub enum ServerEvent {
    ClientConnected { client_id: u32, name: String },
    ClientDisconnected { client_id: u32 },
    ClientInput { client_id: u32, input: PlayerInput },
    Heartbeat { client_id: u32, tick: u32 },
    ClientPing { client_id: u32, ping: Ping },
    RuntimeCommand { client_id: u32, command: RuntimeCommand },
    PlayerReady { client_id: u32, ready: bool },
    StartGame { client_id: u32 },
}

/// Commands from game layer to network layer
#[derive(Debug, Clone)]
pub enum ServerCommand {
    SendSnapshot { client_id: u32, snapshot: WorldSnapshot },
    SendEntityUpdate { client_id: u32, update: EntityUpdate },
    SendEntitySpawned { client_id: u32, spawn: EntitySpawned },
    SendEntityDespawned { client_id: u32, despawn: EntityDespawned },
    BroadcastSnapshot { snapshot: WorldSnapshot },
    BroadcastEntitySpawned { spawn: EntitySpawned },
    SendConfirmation { client_id: u32, confirmation: PlayerConfirmation },
    /// Send a keep-alive heartbeat to the client.
    SendHeartbeat { client_id: u32, tick: u32, server_time: f64 },
    SendPong { client_id: u32, pong: Pong },
    BroadcastLobbyUpdate { update: LobbyUpdate },
    Kick { client_id: u32 },
    /// Send pre-framed raw bytes to a client (already length-prefixed).
    SendRaw { client_id: u32, data: Vec<u8> },
}

/// Connected client with async writer.
pub struct ConnectedClient {
    pub _conn_id: u32,
    pub writer: Arc<tokio::sync::Mutex<tokio::net::tcp::OwnedWriteHalf>>,
}

/// TCP Server state
pub struct TcpServer {
    pub(crate) connections: Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    pub(crate) connection_manager: Arc<Mutex<ConnectionManager>>,
    pub(crate) event_tx: mpsc::Sender<ServerEvent>,
    pub(crate) config: Arc<crate::config::ServerConfig>,
    pub(crate) command_tx: mpsc::Sender<ServerCommand>,
    pub(crate) command_rx: Option<mpsc::Receiver<ServerCommand>>,
    pub(crate) bind_address: SocketAddr,
    pub(crate) simulation: Arc<Mutex<NetworkSimulation>>,
}

impl TcpServer {
    pub fn new(
        connections: Arc<Mutex<HashMap<u32, ConnectedClient>>>,
        conn_manager: Arc<Mutex<ConnectionManager>>,
        event_tx: mpsc::Sender<ServerEvent>,
        config: Arc<crate::config::ServerConfig>,
        simulation: Arc<Mutex<NetworkSimulation>>,
        bind_address: SocketAddr,
        command_tx: mpsc::Sender<ServerCommand>,
        command_rx: Option<mpsc::Receiver<ServerCommand>>,
    ) -> Self {
        Self {
            connections,
            connection_manager: conn_manager,
            event_tx,
            config,
            simulation,
            bind_address,
            command_tx,
            command_rx,
        }
    }

    pub fn command_sender(&self) -> mpsc::Sender<ServerCommand> {
        self.command_tx.clone()
    }

    pub fn connection_manager(&self) -> Arc<Mutex<ConnectionManager>> {
        self.connection_manager.clone()
    }

    pub async fn start(&mut self) -> io::Result<()> {
        let listener = TcpListener::bind(self.bind_address).await?;
        info!("TCP Server listening on {}", self.bind_address);

        let connections = self.connections.clone();
        let conn_manager = self.connection_manager.clone();
        let event_tx = self.event_tx.clone();
        let config = self.config.clone();
        let mut command_rx = self.command_rx.take().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "TcpServer::start() called twice - command_rx already consumed",
            )
        })?;

        // Spawn command handler
        let cmd_connections = connections.clone();
        let simulation = self.simulation.clone();
        let sim_cmds = simulation.clone();
        tokio::spawn(async move {
            handle_commands(&cmd_connections, &mut command_rx, sim_cmds).await;
        });

        // Accept loop
        let mut next_id: u32 = 0;
        loop {
            match listener.accept().await {
                Ok((stream, addr)) => {
                    let current_count = connections.lock().await.len();
                    if current_count >= config.max_connections {
                        warn!("Connection rejected from {} - server full ({}/{})", addr, current_count, config.max_connections);
                        drop(stream);
                        continue;
                    }

                    let client_id = next_id;
                    next_id += 1;
                    let remote_addr = stream.peer_addr()?;

                    {
                        let mut cm = conn_manager.lock().await;
                        cm.add_connection(client_id, remote_addr);
                        if let Some(conn) = cm.get_mut(client_id) {
                            conn.set_state(ConnectionState::Connecting);
                            conn.assign_player(client_id);
                        }
                    }

                    info!("New connection {} from {}", client_id, addr);

                    let conns = connections.clone();
                    let cm = conn_manager.clone();
                    let tx = event_tx.clone();
                    let sim_clone = simulation.clone();
                    let cfg_clone = config.clone();

                    tokio::spawn(async move {
                        handle_client(client_id, stream, remote_addr, conns, cm, tx, sim_clone, cfg_clone).await;
                    });
                }
                Err(e) => {
                    error!("Failed to accept connection: {}", e);
                }
            }
        }
    }
}

pub(crate) async fn handle_commands(
    connections: &Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    command_rx: &mut mpsc::Receiver<ServerCommand>,
    simulation: Arc<Mutex<NetworkSimulation>>,
) {
    while let Some(cmd) = command_rx.recv().await {
        match cmd {
            ServerCommand::SendSnapshot { client_id, snapshot } => {
                let msg = NetworkMessage::WorldSnapshot(snapshot);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send snapshot to {}: {}", client_id, e);
                }
            }
            ServerCommand::SendEntityUpdate { client_id, update } => {
                let msg = NetworkMessage::EntityUpdate(update);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send entity update to {}: {}", client_id, e);
                }
            }
            ServerCommand::SendEntitySpawned { client_id, spawn } => {
                let msg = NetworkMessage::EntitySpawned(spawn);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send entity spawned to {}: {}", client_id, e);
                }
            }
            ServerCommand::SendEntityDespawned { client_id, despawn } => {
                let msg = NetworkMessage::EntityDespawned(despawn);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send entity despawned to {}: {}", client_id, e);
                }
            }
            ServerCommand::BroadcastSnapshot { ref snapshot } => {
                let msg = NetworkMessage::WorldSnapshot(snapshot.clone());
                let data = super::serialize_message(&msg, "NetworkMessage");
                for (cid, result) in broadcast_to_all(connections, &data, &simulation).await {
                    if let Err(e) = result {
                        warn!("Failed to broadcast snapshot to {}: {}", cid, e);
                    }
                }
            }
            ServerCommand::BroadcastEntitySpawned { ref spawn } => {
                let msg = NetworkMessage::EntitySpawned(spawn.clone());
                let data = super::serialize_message(&msg, "NetworkMessage");
                for (cid, result) in broadcast_to_all(connections, &data, &simulation).await {
                    if let Err(e) = result {
                        warn!("Failed to broadcast entity spawned to {}: {}", cid, e);
                    }
                }
            }
            ServerCommand::BroadcastLobbyUpdate { ref update } => {
                let msg = NetworkMessage::LobbyUpdate(update.clone());
                let data = super::serialize_message(&msg, "NetworkMessage");
                for (cid, result) in broadcast_to_all(connections, &data, &simulation).await {
                    if let Err(e) = result {
                        warn!("Failed to broadcast lobby update to {}: {}", cid, e);
                    }
                }
            }
            ServerCommand::SendConfirmation { client_id, confirmation } => {
                let msg = NetworkMessage::PlayerConfirmation(confirmation);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send confirmation to {}: {}", client_id, e);
                }
            }
            ServerCommand::SendHeartbeat { client_id, tick, server_time } => {
                let msg = NetworkMessage::Heartbeat(Heartbeat { tick, server_time });
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send heartbeat to {}: {}", client_id, e);
                }
            }
            ServerCommand::SendPong { client_id, pong } => {
                let msg = NetworkMessage::Pong(pong);
                let data = super::serialize_message(&msg, "NetworkMessage");
                if let Err(e) = send_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send pong to {}: {}", client_id, e);
                }
            }
            ServerCommand::Kick { client_id } => {
                let msg = NetworkMessage::Disconnect;
                let data = super::serialize_message(&msg, "NetworkMessage");
                let _ = send_to_client(connections, client_id, &data, &simulation).await;
                {
                    let conns = connections.lock().await;
                    if let Some(client) = conns.get(&client_id) {
                        drop(client.writer.clone());
                    }
                }
                let mut conns = connections.lock().await;
                conns.remove(&client_id);
            }
            ServerCommand::SendRaw { client_id, data } => {
                if let Err(e) = send_framed_to_client(connections, client_id, &data, &simulation).await {
                    warn!("Failed to send raw data to {}: {}", client_id, e);
                }
            }
        }
    }
}

pub async fn handle_client(
    client_id: u32,
    stream: TcpStream,
    addr: SocketAddr,
    connections: Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    conn_manager: Arc<Mutex<ConnectionManager>>,
    event_tx: mpsc::Sender<ServerEvent>,
    simulation: Arc<Mutex<NetworkSimulation>>,
    config: Arc<crate::config::ServerConfig>,
) {
    let (mut reader, writer) = stream.into_split();
    {
        let mut conns = connections.lock().await;
        conns.insert(client_id, ConnectedClient {
            _conn_id: client_id,
            writer: Arc::new(tokio::sync::Mutex::new(writer)),
        });
    }
    {
        let mut cm = conn_manager.lock().await;
        if let Some(conn) = cm.get_mut(client_id) {
            conn.set_state(ConnectionState::Ready);
        }
    }
    let mut buf = Vec::with_capacity(config.max_msg_bytes);
    let mut rate_window_start = Instant::now();
    let mut rate_msg_count: u32 = 0;
    let mut bandwidth_window_start = Instant::now();
    let mut bandwidth_bytes: u64 = 0;
    loop {
        let mut len_buf = [0u8; 4];
        match reader.read_exact(&mut len_buf).await {
            Ok(_) => {}
            Err(e) => {
                if e.kind() != io::ErrorKind::UnexpectedEof {
                    warn!("Client {} read error: {}", client_id, e);
                }
                break;
            }
        }
        let msg_len = u32::from_le_bytes(len_buf) as usize;
        if msg_len == 0 || msg_len > config.max_msg_bytes {
            warn!("Client {} invalid message length: {} (max {})", client_id, msg_len, config.max_msg_bytes);
            break;
        }
        buf.resize(msg_len, 0);
        match reader.read_exact(&mut buf).await {
            Ok(_) => {}
            Err(e) => {
                warn!("Client {} message read error: {}", client_id, e);
                break;
            }
        }
        let now = Instant::now();
        if now.duration_since(rate_window_start) >= config.rate_limit_window {
            rate_window_start = now;
            rate_msg_count = 0;
        }
        rate_msg_count += 1;
        if rate_msg_count > config.rate_limit_max_msgs {
            warn!("Client {} rate limit exceeded ({} msgs/s) - disconnecting", client_id, rate_msg_count);
            break;
        }
        if now.duration_since(bandwidth_window_start) >= Duration::from_secs(1) {
            bandwidth_window_start = now;
            bandwidth_bytes = 0;
        }
        bandwidth_bytes += 4 + msg_len as u64;
        if bandwidth_bytes > 1_048_576 {
            warn!("Client {} bandwidth limit exceeded ({} bytes/s) - disconnecting", client_id, bandwidth_bytes);
            break;
        }
        match super::deserialize_message::<NetworkMessage>(&buf) {
            Ok(msg) => {
                match msg {
                    NetworkMessage::ConnectRequest(req) => {
                        info!("Client {} connect: {} (verifying)", client_id, req.player_name);
                        let mut cm = conn_manager.lock().await;
                        if cm.is_banned(addr) {
                            warn!("Rejected banned client {} from {}", client_id, addr);
                            let msg = NetworkMessage::ConnectResponse(ConnectResponse {
                                accepted: false,
                                player_id: 0,
                                tick_rate: 0,
                                server_time: 0.0,
                            });
                            let data = super::serialize_message(&msg, "NetworkMessage");
                            let _ = send_to_client(&connections, client_id, &data, &simulation).await;
                            break;
                        }
                        if let Some(conn) = cm.get_mut(client_id) {
                            conn.set_state(ConnectionState::Ready);
                            conn.update_packet();
                        }
                        let response = ConnectResponse {
                            accepted: true,
                            player_id: client_id,
                            tick_rate: 60,
                            server_time: std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs_f64(),
                        };
                        let resp_msg = NetworkMessage::ConnectResponse(response);
                        let data = super::serialize_message(&resp_msg, "NetworkMessage");
                        let _ = send_to_client(&connections, client_id, &data, &simulation).await;
                        let _ = event_tx.send(ServerEvent::ClientConnected {
                            client_id,
                            name: req.player_name,
                        }).await;
                    }
                    NetworkMessage::PlayerInput(input) => {
                        {
                            let mut cm = conn_manager.lock().await;
                            if let Some(conn) = cm.get_mut(client_id) {
                                conn.update_packet();
                            }
                        }
                        let current_time = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        let client_time = input.tick as u64;
                        if current_time > client_time && current_time - client_time > 10 {
                            warn!("Client {} stale input, ignoring", client_id);
                            continue;
                        }
                        let _ = event_tx.send(ServerEvent::ClientInput {
                            client_id,
                            input,
                        }).await;
                    }
                    NetworkMessage::Heartbeat(heartbeat) => {
                        {
                            let mut cm = conn_manager.lock().await;
                            if let Some(conn) = cm.get_mut(client_id) {
                                conn.update_packet();
                                conn.heartbeat_count += 1;
                            }
                        }
                        let _ = event_tx.send(ServerEvent::Heartbeat {
                            client_id,
                            tick: heartbeat.tick,
                        }).await;
                    }
                    NetworkMessage::Disconnect => {
                        info!("Client {} disconnected gracefully", client_id);
                        break;
                    }
                    NetworkMessage::Ping(ping) => {
                        let _ = event_tx.send(ServerEvent::ClientPing {
                            client_id,
                            ping,
                        }).await;
                    }
                    NetworkMessage::RuntimeCommand(cmd) => {
                        info!("Runtime command from client {}: {:?}", client_id, cmd);
                        let _ = event_tx.send(ServerEvent::RuntimeCommand {
                            client_id,
                            command: cmd,
                        }).await;
                    }
                    NetworkMessage::PlayerReady(ready) => {
                        let _ = event_tx.send(ServerEvent::PlayerReady {
                            client_id,
                            ready: ready.ready,
                        }).await;
                    }
                    NetworkMessage::StartGame(start) => {
                        let _ = event_tx.send(ServerEvent::StartGame {
                            client_id: start.client_id,
                        }).await;
                    }
                    _ => {
                        warn!("Unexpected message from client {}: {:?}", client_id, msg);
                    }
                }
            }
            Err(e) => {
                warn!("Client {} deserialize error: {}", client_id, e);
            }
        }
        {
            let mut conns = connections.lock().await;
            conns.remove(&client_id);
        }
        {
            let mut cm = conn_manager.lock().await;
            if let Some(conn) = cm.get_mut(client_id) {
                conn.set_state(ConnectionState::Disconnected);
            }
        }
        let _ = event_tx.send(ServerEvent::ClientDisconnected { client_id }).await;
        info!("Client {} connection closed", client_id);
    }
}

pub async fn send_to_client(
    connections: &Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    client_id: u32,
    data: &[u8],
    simulation: &Arc<Mutex<NetworkSimulation>>,
) -> io::Result<()> {
    if data.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "refusing to send empty (serialization-failed) frame",
        ));
    }
    if super::simulate_network_conditions(simulation).await? {
        return Ok(());
    }
    let writer_arc = {
        let conns = connections.lock().await;
        match conns.get(&client_id) {
            Some(c) => c.writer.clone(),
            None => return Err(io::Error::new(io::ErrorKind::NotFound, "Client not found")),
        }
    };
    let mut writer = writer_arc.lock().await;
    let len = (data.len() as u32).to_le_bytes();
    writer.write_all(&len).await?;
    writer.write_all(data).await?;
    writer.flush().await?;
    Ok(())
}

pub(crate) async fn send_framed_to_client(
    connections: &Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    client_id: u32,
    framed_data: &[u8],
    simulation: &Arc<Mutex<NetworkSimulation>>,
) -> io::Result<()> {
    if framed_data.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "refusing to send empty framed data",
        ));
    }
    if super::simulate_network_conditions(simulation).await? {
        return Ok(());
    }
    let writer_arc = {
        let conns = connections.lock().await;
        match conns.get(&client_id) {
            Some(c) => c.writer.clone(),
            None => return Err(io::Error::new(io::ErrorKind::NotFound, "Client not found")),
        }
    };
    let mut writer = writer_arc.lock().await;
    writer.write_all(framed_data).await?;
    writer.flush().await?;
    Ok(())
}

pub async fn broadcast_to_all(
    connections: &Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    data: &[u8],
    simulation: &Arc<Mutex<NetworkSimulation>>,
) -> Vec<(u32, io::Result<()>)> {
    if data.is_empty() {
        return Vec::new();
    }
    let writers: Vec<(u32, Arc<Mutex<OwnedWriteHalf>>)> = {
        let conns = connections.lock().await;
        conns.iter()
            .map(|(&id, c)| (id, c.writer.clone()))
            .collect()
    };
    let mut results = Vec::with_capacity(writers.len());
    for (client_id, writer_arc) in writers {
        let result = send_to_writer(&writer_arc, data, simulation).await;
        results.push((client_id, result));
    }
    results
}

async fn send_to_writer(writer_arc: &Arc<Mutex<OwnedWriteHalf>>, data: &[u8], simulation: &Arc<Mutex<NetworkSimulation>>) -> io::Result<()> {
    if super::simulate_network_conditions(simulation).await? {
        return Ok(());
    }
    let mut writer = writer_arc.lock().await;
    let len = (data.len() as u32).to_le_bytes();
    writer.write_all(&len).await?;
    writer.write_all(data).await?;
    writer.flush().await?;
    Ok(())
}
