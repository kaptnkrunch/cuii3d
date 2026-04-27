//! UDP Transport for unreliable game state delivery.
//!
//! Tokio UdpSocket implementation for fast, unreliable messages like
//! position updates, projectile state, and other latency-sensitive data.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use thiserror::Error;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

const MAX_UNRELIABLE_MSG_SIZE: usize = 1024;

#[derive(Error, Debug)]
pub enum UdpError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("connection not found: {0}")]
    NotFound(u32),
    #[error("message too large: {0} bytes (max {MAX_UNRELIABLE_MSG_SIZE})")]
    TooLarge(usize),
}

pub struct UdpTransport {
    socket: Arc<UdpSocket>,
    connections: Arc<tokio::sync::Mutex<HashMap<u32, SocketAddr>>>,
    event_tx: mpsc::Sender<UdpEvent>,
}

impl UdpTransport {
    pub async fn new(bind_addr: SocketAddr) -> Result<Self, UdpError> {
        let socket = UdpSocket::bind(bind_addr).await?;
        let (event_tx, _event_rx) = mpsc::channel(256);

        Ok(UdpTransport {
            socket: Arc::new(socket),
            connections: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            event_tx,
        })
    }

    pub fn event_sender(&self) -> mpsc::Sender<UdpEvent> {
        self.event_tx.clone()
    }

    pub async fn register_client(&self, client_id: u32, addr: SocketAddr) {
        let mut conns = self.connections.lock().await;
        conns.insert(client_id, addr);
    }

    pub async fn send_unreliable(&self, client_id: u32, data: &[u8]) -> Result<(), UdpError> {
        if data.len() > MAX_UNRELIABLE_MSG_SIZE {
            return Err(UdpError::TooLarge(data.len()));
        }

        let addr = {
            let conns = self.connections.lock().await;
            conns.get(&client_id).copied()
        };

        if let Some(addr) = addr {
            self.socket.send_to(data, addr).await?;
            Ok(())
        } else {
            Err(UdpError::NotFound(client_id))
        }
    }

    pub async fn broadcast_unreliable(&self, data: &[u8]) -> Result<(), UdpError> {
        if data.len() > MAX_UNRELIABLE_MSG_SIZE {
            return Err(UdpError::TooLarge(data.len()));
        }

        let addrs: Vec<SocketAddr> = {
            let conns = self.connections.lock().await;
            conns.values().copied().collect()
        };

        for addr in addrs {
            let _ = self.socket.send_to(data, addr).await;
        }
        Ok(())
    }

    pub async fn receive(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), UdpError> {
        let (len, addr) = self.socket.recv_from(buf).await?;
        Ok((len, addr))
    }

    pub async fn disconnect(&self, client_id: u32) -> Result<(), UdpError> {
        let mut conns = self.connections.lock().await;
        conns.remove(&client_id);
        Ok(())
    }

    pub async fn remote_address(&self, client_id: u32) -> Option<SocketAddr> {
        let conns = self.connections.lock().await;
        conns.get(&client_id).copied()
    }
}

pub struct UdpConnection {
    socket: Arc<UdpSocket>,
    remote_addr: SocketAddr,
}

impl UdpConnection {
    pub fn send(&self, data: &[u8]) -> Result<(), UdpError> {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            self.socket.send_to(data, self.remote_addr).await?;
            Ok(())
        })
    }

    pub fn close(&self) {}

    pub fn remote_address(&self) -> SocketAddr {
        self.remote_addr
    }
}

#[derive(Debug, Clone)]
pub enum UdpEvent {
    Connected { client_id: u32, remote_addr: SocketAddr },
    Disconnected { client_id: u32 },
    Data { client_id: u32, data: Bytes },
}

impl UdpError {
    pub fn is_timeout(&self) -> bool {
        matches!(self, UdpError::Io(e) if e.kind() == io::ErrorKind::TimedOut)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum UdpNetworkMessage {
    PositionUpdate { entity_id: u32, position: [f32; 3], rotation: [f32; 4] },
    VelocityUpdate { entity_id: u32, velocity: [f32; 3] },
    ProjectileSpawn { projectile_id: u32, position: [f32; 3], velocity: [f32; 3] },
    ProjectileDespawn { projectile_id: u32 },
    Heartbeat { tick: u32, client_time: f64 },
    WorldDelta { tick: u32, delta: Vec<EntityDelta> },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntityDelta {
    pub entity: u32,
    pub position: Option<[f32; 3]>,
    pub rotation: Option<[f32; 4]>,
    pub velocity: Option<[f32; 3]>,
}

// Serialization/Deserialization are now handled by generic helpers in network/mod.rs
