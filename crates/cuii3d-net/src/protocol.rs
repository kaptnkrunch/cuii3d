//! Network protocol types

use cuii3d_ecs::entity::Entity;
use serde::{Deserialize, Serialize};

/// Message type identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Connect,
    Disconnect,
    PlayerInput,
    EntityUpdate,
    WorldSnapshot,
    Heartbeat,
    PlayerConfirmation,
    EntitySpawned,
    EntityDespawned,
    ServerInfo,
    LobbyUpdate,
    PlayerReady,
    StartGame,
}

impl MessageType {
    pub fn id(&self) -> u8 {
        match self {
            MessageType::Connect => 0,
            MessageType::Disconnect => 1,
            MessageType::PlayerInput => 2,
            MessageType::EntityUpdate => 3,
            MessageType::WorldSnapshot => 4,
            MessageType::Heartbeat => 5,
            MessageType::PlayerConfirmation => 6,
            MessageType::EntitySpawned => 7,
            MessageType::EntityDespawned => 8,
            MessageType::ServerInfo => 9,
            MessageType::LobbyUpdate => 10,
            MessageType::PlayerReady => 11,
            MessageType::StartGame => 12,
        }
    }
}

/// Connection request from client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectRequest {
    pub protocol_version: u32,
    pub player_name: String,
}

/// Connection response from server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectResponse {
    pub accepted: bool,
    pub player_id: Entity,
    pub tick_rate: u32,
    pub server_time: f64,
}

/// Player input command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerInput {
    pub tick: u32,
    pub sequence: u32,
    pub position: Option<cuii3d_common::Transform>,
    pub velocity: Option<cuii3d_common::Velocity>,
    pub buttons: u32,
}

/// Player confirmation from server (for reconciliation)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerConfirmation {
    pub tick: u32,
    pub sequence: u32,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
}

/// Entity state update for replication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityUpdate {
    pub entity: Entity,
    pub components: Vec<u8>,
    pub tick: u32,
}

/// World state snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub tick: u32,
    pub server_time: f64,
    pub entities: Vec<EntityState>,
}

/// Individual entity state in snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    pub entity: Entity,
    pub transform: Option<cuii3d_common::Transform>,
    pub velocity: Option<cuii3d_common::Velocity>,
    pub removed: bool,
}

/// Heartbeat for connection keep-alive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Heartbeat {
    pub tick: u32,
    pub server_time: f64,
}

/// Entity spawned notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySpawned {
    pub entity: Entity,
    pub transform: Option<cuii3d_common::Transform>,
    pub velocity: Option<cuii3d_common::Velocity>,
    pub tick: u32,
}

/// Entity despawned notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityDespawned {
    pub entity: Entity,
    pub tick: u32,
}

/// Current state of the server lobby
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LobbyState {
    Waiting,
    ReadyCheck,
    Starting,
    InGame,
}

/// Player information in the lobby
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LobbyPlayer {
    pub client_id: u32,
    pub name: String,
    pub is_ready: bool,
    pub is_host: bool,
}

/// Lobby state update broadcast from server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LobbyUpdate {
    pub state: LobbyState,
    pub players: Vec<LobbyPlayer>,
}

/// Request to change ready status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerReady {
    pub client_id: u32,
    pub ready: bool,
}

/// Request to start the game (host only)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartGame {
    pub client_id: u32,
}

/// Server metadata sent during handshake
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub server_name: String,
    pub map: String,
    pub mode: String,
    pub player_count: u32,
    pub max_players: u32,
}

/// Simple ping for connection testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ping {
    pub client_tick: u32,
    pub timestamp_ms: u64,
}

/// Server pong response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pong {
    pub client_tick: u32,
    pub server_tick: u32,
    pub timestamp_ms: u64,
    pub rtt_ms: u32,
}

/// Unified network message wrapper for all protocol types.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum NetworkMessage {
    ConnectRequest(ConnectRequest),
    ConnectResponse(ConnectResponse),
    PlayerInput(PlayerInput),
    PlayerConfirmation(PlayerConfirmation),
    EntityUpdate(EntityUpdate),
    WorldSnapshot(WorldSnapshot),
    Heartbeat(Heartbeat),
    Disconnect,
    EntitySpawned(EntitySpawned),
    EntityDespawned(EntityDespawned),
    Ping(Ping),
    Pong(Pong),
    RuntimeCommand(RuntimeCommand),
    RuntimeResponse(RuntimeResponse),
    LobbyUpdate(LobbyUpdate),
    PlayerReady(PlayerReady),
    StartGame(StartGame),
}

/// Runtime control commands from clients (admin only).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeCommand {
    SetTimeScale {
        scale: f32,
    },
    SetGravity {
        gravity: f32,
    },
    SetSpawnRate {
        multiplier: f32,
    },
    KickPlayer {
        client_id: u32,
    },
    BanPlayer {
        client_id: u32,
        reason: Option<String>,
    },
    UnbanPlayer {
        client_id: u32,
    },
    Broadcast {
        message: String,
    },
}

/// Runtime control response from server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuntimeResponse {
    Success {
        message: String,
    },
    Error {
        message: String,
    },
    ConfigUpdate {
        time_scale: f32,
        gravity: f32,
        spawn_rate: f32,
    },
}
