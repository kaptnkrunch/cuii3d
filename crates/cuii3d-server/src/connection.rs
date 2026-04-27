//! Connection management module

use std::net::SocketAddr;
use std::time::{Duration, Instant};

/// Bandwidth limit: 1MB/s per client (S05)
pub const BANDWIDTH_LIMIT_BYTES: u64 = 1_048_576;

/// Bandwidth window duration (S05)
const BANDWIDTH_WINDOW: Duration = Duration::from_secs(1);

/// Connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Connecting,
    Connected,
    Authenticating,
    Ready,
    Disconnecting,
    Disconnected,
}

/// Player connection info
pub struct Connection {
    pub id: u32,
    pub address: SocketAddr,
    pub state: ConnectionState,
    pub player_entity: Option<u32>,
    pub connected_at: Instant,
    pub last_packet: Instant,
    pub heartbeat_count: u32,
    pub latency_ms: u32,
    pub jitter_ms: u32,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub writer: Option<tokio::net::tcp::OwnedWriteHalf>,
    pub bandwidth_window_start: Instant,
    pub bandwidth_bytes: u64,
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connection")
            .field("id", &self.id)
            .field("address", &self.address)
            .field("state", &self.state)
            .field("player_entity", &self.player_entity)
            .field("heartbeat_count", &self.heartbeat_count)
            .field("latency_ms", &self.latency_ms)
            .finish()
    }
}

impl Connection {
    pub fn new(id: u32, address: SocketAddr) -> Self {
        let now = Instant::now();
        Self {
            id,
            address,
            state: ConnectionState::Connecting,
            player_entity: None,
            connected_at: now,
            last_packet: now,
            heartbeat_count: 0,
            latency_ms: 0,
            jitter_ms: 0,
            packets_sent: 0,
            packets_received: 0,
            writer: None,
            bandwidth_window_start: now,
            bandwidth_bytes: 0,
        }
    }

    /// Check if connection has timed out
    pub fn is_timed_out(&self, timeout: Duration) -> bool {
        self.last_packet.elapsed() > timeout
    }

    /// Update last packet time
    pub fn update_packet(&mut self) {
        self.last_packet = Instant::now();
    }

    /// Set state
    pub fn set_state(&mut self, state: ConnectionState) {
        self.state = state;
    }

    /// Assign player entity
    pub fn assign_player(&mut self, entity: u32) {
        self.player_entity = Some(entity);
    }

    /// Update latency based on ping round-trip time
    pub fn update_latency(&mut self, rtt_ms: u32) {
        let old = self.latency_ms;
        self.latency_ms = rtt_ms;
        if old > 0 {
            let diff = if rtt_ms > old {
                rtt_ms - old
            } else {
                old - rtt_ms
            };
            self.jitter_ms = (self.jitter_ms + diff) / 2;
        }
    }

    /// Get average latency
    pub fn latency(&self) -> u32 {
        self.latency_ms
    }

    /// Get jitter in ms
    pub fn jitter(&self) -> u32 {
        self.jitter_ms
    }

    /// Track packet sent
    pub fn packet_sent(&mut self) {
        self.packets_sent += 1;
    }

    /// Track packet received
    pub fn packet_received(&mut self) {
        self.packets_received += 1;
    }

    /// Get packet loss (simple calculation)
    pub fn packet_loss(&self) -> f64 {
        let total = self.packets_sent + self.packets_received;
        if total == 0 {
            return 0.0;
        }
        let sent = self.packets_sent as f64;
        let recv = self.packets_received as f64;
        if sent > recv {
            (sent - recv) / sent
        } else {
            0.0
        }
    }

    /// Track bytes sent and check if bandwidth limit exceeded (S05)
    pub fn track_bandwidth(&mut self, bytes: u64) -> bool {
        let now = Instant::now();
        if now.duration_since(self.bandwidth_window_start) >= BANDWIDTH_WINDOW {
            self.bandwidth_window_start = now;
            self.bandwidth_bytes = 0;
        }
        self.bandwidth_bytes += bytes;
        self.bandwidth_bytes > BANDWIDTH_LIMIT_BYTES
    }
}

/// Connection manager
#[derive(Debug, Default)]
pub struct ConnectionManager {
    connections: std::collections::HashMap<u32, Connection>,
    next_id: u32,
    banned: std::collections::HashSet<SocketAddr>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new connection with a caller-supplied ID.
    ///
    /// `TcpServer` maintains its own `next_id` counter and passes it here.
    /// Using a single authoritative counter avoids the subtle divergence that
    /// occurred when `ConnectionManager` kept its own sequential counter: if
    /// `cleanup_timed_out` ever removed an entry, the two counters fell out of
    /// step and all subsequent `get_mut(client_id)` lookups silently missed.
    pub fn add_connection(&mut self, id: u32, address: SocketAddr) {
        self.connections.insert(id, Connection::new(id, address));
        // Keep next_id ahead of any externally supplied IDs so that callers
        // who still use the auto-increment path don't collide.
        if id >= self.next_id {
            self.next_id = id + 1;
        }
    }

    /// Get connection by ID
    pub fn get(&self, id: u32) -> Option<&Connection> {
        self.connections.get(&id)
    }

    /// Get mutable connection
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Connection> {
        self.connections.get_mut(&id)
    }

    /// Remove connection
    pub fn remove(&mut self, id: u32) -> Option<Connection> {
        self.connections.remove(&id)
    }

    /// Get all connections in a state
    pub fn connections_in_state(&self, state: ConnectionState) -> Vec<&Connection> {
        self.connections
            .values()
            .filter(|c| c.state == state)
            .collect()
    }

    /// Count connections
    pub fn count(&self) -> usize {
        self.connections.len()
    }

    /// Clean up timed out connections
    pub fn cleanup_timed_out(&mut self, timeout: Duration) -> Vec<u32> {
        let timed_out: Vec<u32> = self
            .connections
            .iter()
            .filter(|(_, c)| c.is_timed_out(timeout))
            .map(|(id, _)| *id)
            .collect();

        for id in &timed_out {
            self.connections.remove(id);
        }

        timed_out
    }

    /// Get banned addresses
    pub fn banned_addresses(&self) -> &std::collections::HashSet<SocketAddr> {
        &self.banned
    }

    /// Ban an address
    pub fn ban_address(&mut self, addr: SocketAddr) {
        self.banned.insert(addr);
    }

    /// Unban an address
    pub fn unban_address(&mut self, addr: SocketAddr) {
        self.banned.remove(&addr);
    }

    /// Check if address is banned
    pub fn is_banned(&self, addr: SocketAddr) -> bool {
        self.banned.contains(&addr)
    }
}
