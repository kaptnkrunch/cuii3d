//! Network Dispatcher - routes messages between TCP (reliable) and UDP (unreliable) transports.
//!
//! This component ensures that high-frequency game state (transforms, etc.) is sent over UDP,
//! while critical events (connect, chat, game state changes) are sent over TCP.

use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use std::collections::HashMap;

use crate::network::tcp_server::{NetworkMessage, ConnectedClient, NetworkSimulation, ServerEvent, ServerCommand};
use crate::network::udp::{UdpTransport, UdpNetworkMessage};

/// NetworkDispatcher manages the routing of messages across different transports.
pub struct NetworkDispatcher {
    pub(crate) connections: Arc<Mutex<HashMap<u32, ConnectedClient>>>,
    pub(crate) connection_manager: Arc<Mutex<crate::connection::ConnectionManager>>,
    pub(crate) simulation: Arc<Mutex<NetworkSimulation>>,
    pub(crate) udp_transport: Arc<UdpTransport>,
    pub(crate) event_tx: mpsc::Sender<ServerEvent>,
    pub(crate) event_rx: Mutex<Option<mpsc::Receiver<ServerEvent>>>,
    pub(crate) command_tx: mpsc::Sender<ServerCommand>,
    pub(crate) command_rx: Mutex<Option<mpsc::Receiver<ServerCommand>>>,
}

impl NetworkDispatcher {
    /// Creates a new NetworkDispatcher.
    pub fn new(
        connections: Arc<Mutex<HashMap<u32, ConnectedClient>>>,
        connection_manager: Arc<Mutex<crate::connection::ConnectionManager>>,
        simulation: Arc<Mutex<NetworkSimulation>>,
        udp_transport: Arc<UdpTransport>,
    ) -> Self {
        let (event_tx, event_rx) = mpsc::channel(256);
        let (command_tx, command_rx) = mpsc::channel(256);
        
        Self {
            connections,
            connection_manager,
            simulation,
            udp_transport,
            event_tx,
            event_rx: Mutex::new(Some(event_rx)),
            command_tx,
            command_rx: Mutex::new(Some(command_rx)),
        }
    }


    /// Sends a reliable message via TCP.
    pub async fn send_reliable(&self, client_id: u32, msg: NetworkMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let data = bincode::serialize(&msg)?;
        
        crate::network::tcp_server::send_to_client(
            &self.connections,
            client_id,
            &data,
            &self.simulation
        ).await?;
        
        Ok(())
    }

    /// Sends an unreliable message via UDP.
    pub async fn send_unreliable(&self, client_id: u32, msg: UdpNetworkMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let data = bincode::serialize(&msg)?;
        self.udp_transport.send_unreliable(client_id, &data).await?;
        Ok(())
    }

    /// Broadcasts a reliable message to all connected clients via TCP.
    pub async fn broadcast_reliable(&self, msg: NetworkMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let data = bincode::serialize(&msg)?;
        
        crate::network::tcp_server::broadcast_to_all(
            &self.connections,
            &data,
            &self.simulation
        ).await;
        
        Ok(())
    }

    /// Broadcasts an unreliable message to all connected clients via UDP.
    pub async fn broadcast_unreliable(&self, msg: UdpNetworkMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let data = bincode::serialize(&msg)?;
        self.udp_transport.broadcast_unreliable(&data).await?;
        Ok(())
    }
}

// Rust guideline compliant 2026-02-21
