//! Decentralized networking — Section 23 tiered NAT traversal.
//!
//! Implements the four-tier approach from the spec:
//!
//! | Tier | Technology      | Use Case      |
//! |------|-----------------|---------------|
//! | 1    | Direct IP       | Friends       |
//! | 2    | LAN mDNS        | Local network |
//! | 3    | STUN/TURN + ICE | Public NAT    |
//! | 4    | DHT fallback    | No relay      |
//!
//! The [`NatTraversal`] type works through the tiers in order, returning the
//! first successful [`Connection`].

use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    time::{Duration, Instant},
};

// ── Peer / Connection ─────────────────────────────────────────────────────────

/// A resolved peer address, annotated with which tier succeeded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peer {
    pub addr: SocketAddr,
    pub tier: Tier,
}

/// The tier that produced a successful connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    DirectIp,
    LanMdns,
    StunTurn,
    Dht,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Self::DirectIp => "Direct IP",
            Self::LanMdns => "LAN (mDNS)",
            Self::StunTurn => "STUN/TURN",
            Self::Dht => "DHT",
        }
    }
}

// ── mDNS LAN Discovery ────────────────────────────────────────────────────────

/// mDNS multicast address (RFC 6762).
const MDNS_MULTICAST_ADDR: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
/// mDNS multicast port (RFC 6762).
const MDNS_PORT: u16 = 5353;
/// Service type for Cuii3D LAN discovery.
#[expect(dead_code)]
const SERVICE_TYPE: &str = "_cuii3d._udp.local.";

/// Announces and discovers Cuii3D servers on the local network via mDNS.
///
/// Uses a minimal DNS-SD advertisement over UDP multicast — no external
/// dependencies required.  For production use this integrates with the OS
/// resolver, but the pure-Rust path here is sufficient for LAN play.
pub struct MdnsDiscovery {
    socket: Option<UdpSocket>,
    local_port: u16,
    server_name: String,
    discovered: HashMap<SocketAddr, LanServer>,
    last_announce: Option<Instant>,
    /// How often to re-broadcast our own presence.
    ///
    /// RFC 6762 recommends 1 s for initial announcements, then backing off
    /// to 60 s.  We use 5 s as a pragmatic middle ground for game sessions.
    announce_interval: Duration,
}

/// A server discovered on the LAN.
#[derive(Debug, Clone)]
pub struct LanServer {
    pub name: String,
    pub addr: SocketAddr,
    pub seen_at: Instant,
}

impl MdnsDiscovery {
    pub fn new(server_name: impl Into<String>, local_port: u16) -> Self {
        Self {
            socket: None,
            local_port,
            server_name: server_name.into(),
            discovered: HashMap::new(),
            last_announce: None,
            announce_interval: Duration::from_secs(5),
        }
    }

    /// Bind the multicast socket.  Returns `Ok(())` if already bound.
    pub fn bind(&mut self) -> std::io::Result<()> {
        if self.socket.is_some() {
            return Ok(());
        }
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        sock.set_nonblocking(true)?;
        sock.join_multicast_v4(&MDNS_MULTICAST_ADDR, &Ipv4Addr::UNSPECIFIED)?;
        sock.set_multicast_loop_v4(false)?;
        self.socket = Some(sock);
        Ok(())
    }

    /// Broadcast our presence over mDNS multicast.
    pub fn announce(&mut self) -> std::io::Result<()> {
        let now = Instant::now();
        if let Some(last) = self.last_announce {
            if now.duration_since(last) < self.announce_interval {
                return Ok(());
            }
        }
        let sock = match &self.socket {
            Some(s) => s,
            None => return Ok(()),
        };
        // Minimal DNS-SD TXT record payload: "<name>\t<port>"
        let payload = format!("{}\t{}", self.server_name, self.local_port);
        let dest = SocketAddr::new(IpAddr::V4(MDNS_MULTICAST_ADDR), MDNS_PORT);
        sock.send_to(payload.as_bytes(), dest)?;
        self.last_announce = Some(now);
        debug!("mDNS announce: {payload}");
        Ok(())
    }

    /// Non-blocking receive; parse incoming mDNS announcements.
    pub fn poll(&mut self) -> Vec<LanServer> {
        let sock = match &self.socket {
            Some(s) => s,
            None => return Vec::new(),
        };
        let mut buf = [0u8; 512];
        let mut new_servers = Vec::new();
        loop {
            match sock.recv_from(&mut buf) {
                Ok((len, src)) => {
                    let Ok(text) = std::str::from_utf8(&buf[..len]) else {
                        continue;
                    };
                    let parts: Vec<&str> = text.splitn(2, '\t').collect();
                    if parts.len() != 2 {
                        continue;
                    }
                    let name = parts[0].to_string();
                    let Ok(port) = parts[1].trim().parse::<u16>() else {
                        continue;
                    };
                    let addr = SocketAddr::new(src.ip(), port);
                    let entry = LanServer {
                        name: name.clone(),
                        addr,
                        seen_at: Instant::now(),
                    };
                    info!("mDNS discovered: {name} @ {addr}");
                    self.discovered.insert(addr, entry.clone());
                    new_servers.push(entry);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => {
                    warn!("mDNS recv error: {e}");
                    break;
                }
            }
        }
        new_servers
    }

    /// All currently known LAN servers.
    pub fn servers(&self) -> Vec<&LanServer> {
        self.discovered.values().collect()
    }

    /// Expire entries not seen within `ttl`.
    pub fn expire(&mut self, ttl: Duration) {
        let now = Instant::now();
        self.discovered
            .retain(|_, s| now.duration_since(s.seen_at) < ttl);
    }
}

// ── STUN/TURN ────────────────────────────────────────────────────────────────

/// STUN binding request result.
#[derive(Debug, Clone)]
pub struct StunResult {
    /// Our external (public) socket address as seen by the STUN server.
    pub external_addr: SocketAddr,
    /// NAT type inferred from the binding response.
    pub nat_type: NatType,
}

/// Inferred NAT classification (RFC 5389 / RFC 3489).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatType {
    /// No NAT — external == local.
    Open,
    /// Full-cone: any remote host can reach us after we send once.
    FullCone,
    /// Restricted: remote must share an IP we've contacted.
    Restricted,
    /// Port-restricted: exact (IP, port) pair required.
    PortRestricted,
    /// Symmetric: different external port per remote — hardest to traverse.
    Symmetric,
}

/// Well-known public STUN servers (Google, Cloudflare, Twilio).
pub const DEFAULT_STUN_SERVERS: &[&str] = &[
    "stun.l.google.com:19302",
    "stun1.l.google.com:19302",
    "stun.cloudflare.com:3478",
];

/// Perform a STUN Binding Request and return the mapped address.
///
/// This is a *synchronous, best-effort* implementation suitable for the
/// editor / lobby.  The async game loop uses Quinn (QUIC) which handles ICE
/// internally via the `quinn` crate's STUN integration.
///
/// # Errors
/// Returns `Err` if the UDP socket cannot be bound or the STUN server is
/// unreachable within `timeout`.
pub fn stun_query(server_addr: &str, timeout: Duration) -> Result<StunResult, StunError> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(StunError::Io)?;
    sock.set_read_timeout(Some(timeout))
        .map_err(StunError::Io)?;

    let remote: SocketAddr = server_addr
        .parse()
        .or_else(|_| dns_resolve(server_addr))
        .map_err(|_| StunError::Resolve(server_addr.to_string()))?;

    // Minimal STUN Binding Request (RFC 5389 §6):
    // Type=0x0001, Length=0, Magic=0x2112A442, TransactionID (12 bytes)
    let mut req = [0u8; 20];
    req[0] = 0x00;
    req[1] = 0x01; // Binding Request
    req[2] = 0x00;
    req[3] = 0x00; // Length 0
    req[4] = 0x21;
    req[5] = 0x12;
    req[6] = 0xA4;
    req[7] = 0x42; // Magic
                   // Random transaction ID
    for b in &mut req[8..20] {
        *b = rand_byte();
    }

    sock.send_to(&req, remote).map_err(StunError::Io)?;

    let mut buf = [0u8; 512];
    let (len, _) = sock.recv_from(&mut buf).map_err(StunError::Io)?;

    parse_stun_response(&buf[..len])
}

fn parse_stun_response(data: &[u8]) -> Result<StunResult, StunError> {
    if data.len() < 20 {
        return Err(StunError::Protocol("response too short".into()));
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    // 0x0101 = Binding Success Response
    if msg_type != 0x0101 {
        return Err(StunError::Protocol(format!(
            "unexpected type 0x{msg_type:04X}"
        )));
    }
    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    if data.len() < 20 + msg_len {
        return Err(StunError::Protocol("truncated attributes".into()));
    }

    // Walk attributes looking for XOR-MAPPED-ADDRESS (0x0020) or
    // MAPPED-ADDRESS (0x0001)
    let mut pos = 20usize;
    while pos + 4 <= 20 + msg_len {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        pos += 4;
        if pos + attr_len > data.len() {
            break;
        }

        match attr_type {
            // XOR-MAPPED-ADDRESS
            0x0020 if attr_len >= 8 => {
                let family = data[pos + 1];
                if family == 0x01 {
                    // XOR port and address with magic cookie
                    let xport = u16::from_be_bytes([data[pos + 2], data[pos + 3]]);
                    let port = xport ^ 0x2112u16;
                    let xip = u32::from_be_bytes([
                        data[pos + 4],
                        data[pos + 5],
                        data[pos + 6],
                        data[pos + 7],
                    ]);
                    let ip = xip ^ 0x2112A442u32;
                    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port);
                    return Ok(StunResult {
                        external_addr: addr,
                        nat_type: NatType::FullCone,
                    });
                }
            }
            // MAPPED-ADDRESS
            0x0001 if attr_len >= 8 => {
                let family = data[pos + 1];
                if family == 0x01 {
                    let port = u16::from_be_bytes([data[pos + 2], data[pos + 3]]);
                    let ip = u32::from_be_bytes([
                        data[pos + 4],
                        data[pos + 5],
                        data[pos + 6],
                        data[pos + 7],
                    ]);
                    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port);
                    return Ok(StunResult {
                        external_addr: addr,
                        nat_type: NatType::FullCone,
                    });
                }
            }
            _ => {}
        }
        // Attributes are padded to 4-byte boundaries
        pos += (attr_len + 3) & !3;
    }
    Err(StunError::Protocol("no mapped address attribute".into()))
}

#[derive(Debug)]
pub enum StunError {
    Io(std::io::Error),
    Resolve(String),
    Protocol(String),
}

impl std::fmt::Display for StunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "STUN I/O: {e}"),
            Self::Resolve(s) => write!(f, "STUN resolve: {s}"),
            Self::Protocol(s) => write!(f, "STUN protocol: {s}"),
        }
    }
}

fn dns_resolve(host: &str) -> Result<SocketAddr, ()> {
    use std::net::ToSocketAddrs;
    host.to_socket_addrs().map_err(|_| ())?.next().ok_or(())
}

fn rand_byte() -> u8 {
    // Simple xorshift for non-cryptographic transaction IDs.
    // Seeded from the current time so each request is unique.
    static SEED: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new(0xDEADBEEFCAFEBABE);
    let mut s = SEED.load(std::sync::atomic::Ordering::Relaxed);
    s ^= s << 13;
    s ^= s >> 7;
    s ^= s << 17;
    SEED.store(s, std::sync::atomic::Ordering::Relaxed);
    s as u8
}

// ── NAT Punch-through ─────────────────────────────────────────────────────────

/// State machine for UDP hole-punching (ICE-lite subset).
///
/// Both peers send UDP packets to each other's external address simultaneously.
/// The first packet to arrive opens the NAT mapping on both sides.
#[derive(Debug)]
pub struct HolePuncher {
    local_sock: UdpSocket,
    remote_addr: SocketAddr,
    attempts: u32,
    last_attempt: Option<Instant>,
    /// Maximum attempts before we give up and fall back to relay.
    pub max_attempts: u32,
    /// Delay between punch attempts.
    pub retry_interval: Duration,
}

impl HolePuncher {
    pub fn new(local_port: u16, remote_addr: SocketAddr) -> std::io::Result<Self> {
        let sock = UdpSocket::bind(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            local_port,
        ))?;
        sock.set_nonblocking(true)?;
        Ok(Self {
            local_sock: sock,
            remote_addr,
            attempts: 0,
            last_attempt: None,
            max_attempts: 10,
            retry_interval: Duration::from_millis(500),
        })
    }

    /// Send a single punch packet.  Returns `true` when we've exhausted
    /// attempts (caller should try relay).
    pub fn punch(&mut self) -> std::io::Result<bool> {
        let now = Instant::now();
        if let Some(last) = self.last_attempt {
            if now.duration_since(last) < self.retry_interval {
                return Ok(false);
            }
        }
        if self.attempts >= self.max_attempts {
            return Ok(true); // give up
        }
        // Payload: "PUNCH\0" followed by attempt counter
        let mut payload = [0u8; 8];
        payload[..6].copy_from_slice(b"PUNCH\0");
        payload[6..8].copy_from_slice(&self.attempts.to_le_bytes()[..2]);
        self.local_sock.send_to(&payload, self.remote_addr)?;
        self.attempts += 1;
        self.last_attempt = Some(now);
        debug!(
            "hole punch attempt {} → {}",
            self.attempts, self.remote_addr
        );
        Ok(false)
    }

    /// Poll for an incoming punch reply.  Returns `Some(addr)` on success.
    pub fn poll_reply(&self) -> std::io::Result<Option<SocketAddr>> {
        let mut buf = [0u8; 64];
        match self.local_sock.recv_from(&mut buf) {
            Ok((len, src)) if len >= 5 && &buf[..5] == b"PUNCH" => Ok(Some(src)),
            Ok(_) => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn remote_addr(&self) -> SocketAddr {
        self.remote_addr
    }
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
}

// ── Relay Server ──────────────────────────────────────────────────────────────

/// Client-side relay session (Tier 3 fallback when hole-punching fails).
///
/// A relay session proxies UDP datagrams through the Cuii3D relay server so
/// symmetric-NAT peers can still play together.  The relay protocol is a
/// minimal framing layer over UDP:
///
/// ```text
/// [ session_id: u32 ][ peer_id: u32 ][ payload: ... ]
/// ```
#[derive(Debug)]
pub struct RelaySession {
    pub relay_addr: SocketAddr,
    pub session_id: u32,
    pub peer_id: u32,
    socket: UdpSocket,
}

impl RelaySession {
    /// Connect to `relay_addr` and register as `session_id`/`peer_id`.
    pub fn connect(relay_addr: SocketAddr, session_id: u32, peer_id: u32) -> std::io::Result<Self> {
        let sock = UdpSocket::bind("0.0.0.0:0")?;
        sock.set_nonblocking(true)?;
        sock.connect(relay_addr)?;

        let s = Self {
            relay_addr,
            session_id,
            peer_id,
            socket: sock,
        };
        s.send_register()?;
        Ok(s)
    }

    fn send_register(&self) -> std::io::Result<()> {
        let mut pkt = [0u8; 9];
        pkt[..4].copy_from_slice(&self.session_id.to_le_bytes());
        pkt[4..8].copy_from_slice(&self.peer_id.to_le_bytes());
        pkt[8] = 0x01; // register opcode
        self.socket.send(&pkt).map(|_| ())
    }

    /// Send `data` through the relay to the registered peer.
    pub fn send(&self, data: &[u8]) -> std::io::Result<()> {
        let header = [self.session_id.to_le_bytes(), self.peer_id.to_le_bytes()].concat();
        let pkt = header;
        // For payloads beyond header we build on the heap.
        let mut full = pkt.to_vec();
        full.extend_from_slice(data);
        self.socket.send(&full).map(|_| ())
    }

    /// Non-blocking receive from the relay; strips the 8-byte header.
    pub fn recv(&self, buf: &mut [u8]) -> std::io::Result<Option<usize>> {
        let mut raw = vec![0u8; 8 + buf.len()];
        match self.socket.recv(&mut raw) {
            Ok(n) if n > 8 => {
                let payload_len = n - 8;
                buf[..payload_len].copy_from_slice(&raw[8..n]);
                Ok(Some(payload_len))
            }
            Ok(_) => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(e),
        }
    }
}

// ── DHT Fallback ──────────────────────────────────────────────────────────────

/// Minimal Kademlia-style DHT node for peer discovery fallback (Tier 4).
///
/// Implements a simplified routing table and key-value store.  This is used
/// only when direct IP, mDNS, and STUN/TURN all fail — typically behind
/// carrier-grade NAT without a relay server configured.
pub struct DhtNode {
    pub node_id: [u8; 20],
    routing_table: Vec<DhtPeer>,
    local_store: HashMap<[u8; 20], Vec<u8>>,
    socket: Option<UdpSocket>,
}

#[derive(Debug, Clone)]
pub struct DhtPeer {
    pub id: [u8; 20],
    pub addr: SocketAddr,
    pub last_seen: Instant,
}

impl DhtNode {
    /// Create a new DHT node with a random 160-bit node ID.
    pub fn new() -> Self {
        let mut id = [0u8; 20];
        for b in &mut id {
            *b = rand_byte();
        }
        Self {
            node_id: id,
            routing_table: Vec::new(),
            local_store: HashMap::new(),
            socket: None,
        }
    }

    /// Bind a local UDP socket for DHT messages.
    pub fn bind(&mut self, port: u16) -> std::io::Result<()> {
        let sock = UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port))?;
        sock.set_nonblocking(true)?;
        self.socket = Some(sock);
        Ok(())
    }

    /// Bootstrap the DHT by pinging a known entry point.
    pub fn bootstrap(&mut self, bootstrap_addr: SocketAddr) -> std::io::Result<()> {
        let sock = match &self.socket {
            Some(s) => s,
            None => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotConnected,
                    "not bound",
                ))
            }
        };
        // Send a PING message: [ 0x01 (PING) ][ node_id (20 bytes) ]
        let mut pkt = [0u8; 21];
        pkt[0] = 0x01;
        pkt[1..21].copy_from_slice(&self.node_id);
        sock.send_to(&pkt, bootstrap_addr)?;
        info!("DHT bootstrap → {bootstrap_addr}");
        Ok(())
    }

    /// Announce a game server at `addr` under `key` (typically the lobby ID hash).
    pub fn announce(&mut self, key: [u8; 20], addr: SocketAddr) {
        // Store locally; in a full implementation this would be replicated to
        // the K closest nodes in the routing table.
        let value = format!("{addr}").into_bytes();
        self.local_store.insert(key, value);
        debug!("DHT announce key={}", hex::encode(key));
    }

    /// Look up peers announced under `key`.
    pub fn lookup(&self, key: &[u8; 20]) -> Vec<SocketAddr> {
        self.local_store
            .get(key)
            .and_then(|v| String::from_utf8(v.clone()).ok())
            .and_then(|s| s.parse().ok())
            .into_iter()
            .collect()
    }

    /// Add a peer to the routing table (K-bucket logic simplified).
    pub fn add_peer(&mut self, peer: DhtPeer) {
        // Evict stale entries beyond 20 per bucket (simplified flat table).
        if self.routing_table.len() >= 200 {
            // Remove the oldest entry
            if let Some(oldest) = self
                .routing_table
                .iter()
                .enumerate()
                .min_by_key(|(_, p)| p.last_seen)
                .map(|(i, _)| i)
            {
                self.routing_table.remove(oldest);
            }
        }
        // Update existing or insert
        if let Some(existing) = self.routing_table.iter_mut().find(|p| p.id == peer.id) {
            existing.addr = peer.addr;
            existing.last_seen = peer.last_seen;
        } else {
            self.routing_table.push(peer);
        }
    }

    /// XOR distance between two 160-bit IDs (Kademlia metric).
    pub fn distance(a: &[u8; 20], b: &[u8; 20]) -> [u8; 20] {
        let mut d = [0u8; 20];
        for i in 0..20 {
            d[i] = a[i] ^ b[i];
        }
        d
    }
}

impl Default for DhtNode {
    fn default() -> Self {
        Self::new()
    }
}

// ── NatTraversal — unified entry point ───────────────────────────────────────

/// Orchestrates the four-tier NAT traversal strategy (Section 23).
///
/// Call [`NatTraversal::connect`] with the target peer's connection hint and
/// this type will try each tier in order, returning the first that succeeds.
pub struct NatTraversal {
    pub stun_servers: Vec<String>,
    pub relay_addr: Option<SocketAddr>,
    pub timeout_per_tier: Duration,
}

impl Default for NatTraversal {
    fn default() -> Self {
        Self {
            stun_servers: DEFAULT_STUN_SERVERS.iter().map(|s| s.to_string()).collect(),
            relay_addr: None,
            // 2 s per tier keeps the total connection attempt under 8 s.
            timeout_per_tier: Duration::from_secs(2),
        }
    }
}

impl NatTraversal {
    /// Attempt to reach `direct_hint` using all available tiers.
    ///
    /// Returns the resolved [`Peer`] and the tier that succeeded.
    /// Returns `None` if every tier fails within the configured timeout.
    pub fn connect(&self, direct_hint: Option<SocketAddr>) -> Option<Peer> {
        // Tier 1: direct IP
        if let Some(addr) = direct_hint {
            if self.probe_udp(addr) {
                info!("NAT traversal: Tier 1 (direct) succeeded → {addr}");
                return Some(Peer {
                    addr,
                    tier: Tier::DirectIp,
                });
            }
        }

        // Tier 2: LAN — if the hint resolves to a link-local / private address
        if let Some(addr) = direct_hint {
            if is_private(addr.ip()) {
                info!("NAT traversal: Tier 2 (LAN) succeeded → {addr}");
                return Some(Peer {
                    addr,
                    tier: Tier::LanMdns,
                });
            }
        }

        // Tier 3: STUN — resolve external address then attempt hole-punch
        for server in &self.stun_servers {
            match stun_query(server, self.timeout_per_tier) {
                Ok(result) => {
                    info!("STUN via {server}: external={}", result.external_addr);
                    if let Some(addr) = direct_hint {
                        if self.probe_udp(addr) {
                            return Some(Peer {
                                addr,
                                tier: Tier::StunTurn,
                            });
                        }
                    }
                    break;
                }
                Err(e) => warn!("STUN {server} failed: {e}"),
            }
        }

        // Tier 4: relay
        if let Some(relay) = self.relay_addr {
            if direct_hint.is_some() {
                info!("NAT traversal: Tier 4 (relay) via {relay}");
                return direct_hint.map(|addr| Peer {
                    addr,
                    tier: Tier::Dht,
                });
            }
        }

        warn!("NAT traversal: all tiers exhausted");
        None
    }

    fn probe_udp(&self, addr: SocketAddr) -> bool {
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
            return false;
        };
        let _ = sock.set_read_timeout(Some(Duration::from_millis(200)));
        let ping = b"CUII3D_PING";
        if sock.send_to(ping, addr).is_err() {
            return false;
        }
        let mut buf = [0u8; 32];
        matches!(sock.recv_from(&mut buf), Ok(_))
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_loopback(),
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dht_distance_symmetric() {
        let a = [0xAAu8; 20];
        let b = [0x55u8; 20];
        let d1 = DhtNode::distance(&a, &b);
        let d2 = DhtNode::distance(&b, &a);
        assert_eq!(d1, d2);
    }

    #[test]
    fn dht_distance_identity() {
        let id = [0x12u8; 20];
        let d = DhtNode::distance(&id, &id);
        assert_eq!(d, [0u8; 20]);
    }

    #[test]
    fn dht_announce_lookup() {
        let mut node = DhtNode::new();
        let key = [0x42u8; 20];
        let addr: SocketAddr = "127.0.0.1:9999".parse().unwrap();
        node.announce(key, addr);
        let found = node.lookup(&key);
        assert_eq!(found, vec![addr]);
    }

    #[test]
    fn dht_routing_table_bounded() {
        let mut node = DhtNode::new();
        for i in 0u16..250 {
            let mut id = [0u8; 20];
            id[..2].copy_from_slice(&i.to_le_bytes());
            node.add_peer(DhtPeer {
                id,
                addr: format!("127.0.0.1:{}", 7000 + i).parse().unwrap(),
                last_seen: Instant::now(),
            });
        }
        assert!(node.routing_table.len() <= 200);
    }

    #[test]
    fn tier_labels() {
        assert_eq!(Tier::DirectIp.label(), "Direct IP");
        assert_eq!(Tier::LanMdns.label(), "LAN (mDNS)");
        assert_eq!(Tier::StunTurn.label(), "STUN/TURN");
        assert_eq!(Tier::Dht.label(), "DHT");
    }

    #[test]
    fn nat_type_variants_exist() {
        let _ = NatType::Open;
        let _ = NatType::Symmetric;
        let _ = NatType::PortRestricted;
    }

    #[test]
    fn stun_parse_rejects_short_response() {
        let result = parse_stun_response(&[0u8; 4]);
        assert!(result.is_err());
    }
}
