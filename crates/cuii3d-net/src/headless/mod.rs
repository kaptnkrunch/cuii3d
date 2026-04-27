//! Headless network test client - connects to server, sends pings, reports RTT
//! No graphics needed. Pure TCP + bincode.

use std::net::SocketAddr;
use std::time::Instant;


use log::{info, warn};
use crate::protocol::{Ping, Pong};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Network message enum (must match server/client)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum NetworkMessage {
    ConnectRequest(crate::protocol::ConnectRequest),
    ConnectResponse(crate::protocol::ConnectResponse),
    PlayerInput(crate::protocol::PlayerInput),
    PlayerConfirmation(crate::protocol::PlayerConfirmation),
    EntityUpdate(crate::protocol::EntityUpdate),
    WorldSnapshot(crate::protocol::WorldSnapshot),
    Heartbeat(crate::protocol::Heartbeat),
    Disconnect,
    EntitySpawned(crate::protocol::EntitySpawned),
    EntityDespawned(crate::protocol::EntityDespawned),
    Ping(Ping),
    Pong(Pong),
}

fn serialize_msg(msg: &NetworkMessage) -> Vec<u8> {
    bincode::serialize(msg).unwrap_or_default()
}

fn deserialize_msg(data: &[u8]) -> Result<NetworkMessage, String> {
    bincode::deserialize(data).map_err(|e| e.to_string())
}

async fn send_raw(writer: &mut tokio::net::tcp::OwnedWriteHalf, data: &[u8]) -> std::io::Result<()> {
    let len = (data.len() as u32).to_le_bytes();
    writer.write_all(&len).await?;
    writer.write_all(data).await?;
    writer.flush().await?;
    Ok(())
}

/// Headless client that connects to server and runs ping/pong
pub struct HeadlessClient {
    frame_count: u64,
    connected: bool,
    player_id: u32,
    tick_rate: u32,
    last_rtt_ms: u32,
    server_tick: u32,
    last_ping: Instant,
    ping_count: u32,
}

impl HeadlessClient {
    pub fn new() -> Self {
        Self {
            frame_count: 0,
            connected: false,
            player_id: 0,
            tick_rate: 0,
            last_rtt_ms: 0,
            server_tick: 0,
            last_ping: Instant::now(),
            ping_count: 0,
        }
    }

    /// Connect to server and run network loop (blocking, no graphics)
    pub async fn run(&mut self, address: SocketAddr, name: &str) {
        info!("[Headless] Connecting to {}...", address);

        let stream = match TcpStream::connect(address).await {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[Headless] Failed to connect: {}", e);
                eprintln!("[Headless] Make sure the server is running on {}", address);
                std::process::exit(1);
            }
        };

        info!("[Headless] TCP connected!");

        let (mut reader, mut writer) = stream.into_split();

        // Send connect request
        let connect = NetworkMessage::ConnectRequest(
            crate::protocol::ConnectRequest {
                protocol_version: 1,
                player_name: name.to_string(),
            },
        );
        let data = serialize_msg(&connect);
        send_raw(&mut writer, &data).await.expect("Failed to send connect");
        info!("[Headless] Sent ConnectRequest (name={})", name);

        // Read response
        let mut len_buf = [0u8; 4];
        match reader.read_exact(&mut len_buf).await {
            Ok(_) => {}
            Err(e) => {
                eprintln!("[Headless] Failed to read response: {}", e);
                std::process::exit(1);
            }
        }
        let msg_len = u32::from_le_bytes(len_buf) as usize;
        let mut msg_buf = vec![0u8; msg_len];
        reader.read_exact(&mut msg_buf).await.expect("Failed to read message");

        match deserialize_msg(&msg_buf) {
            Ok(NetworkMessage::ConnectResponse(resp)) => {
                if resp.accepted {
                    self.connected = true;
                    self.player_id = resp.player_id;
                    self.tick_rate = resp.tick_rate;
                    info!("[Headless] CONNECTED! player_id={} tick_rate={}", self.player_id, self.tick_rate);
                    println!();
                    println!("╔══════════════════════════════════════════════╗");
                    println!("║         Headless Client Connected            ║");
                    println!("╠══════════════════════════════════════════════╣");
                    println!("║ Server:  {:<30}║", address.to_string());
                    println!("║ Player:  {:<30}║", format!("id={}", self.player_id));
                    println!("║ Tick:    {:<30}║", format!("{} Hz", self.tick_rate));
                    println!("╚══════════════════════════════════════════════╝");
                    println!();
                } else {
                    eprintln!("[Headless] Server rejected connection");
                    std::process::exit(1);
                }
            }
            Ok(other) => {
                eprintln!("[Headless] Expected ConnectResponse, got: {:?}", other);
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("[Headless] Deserialize error: {}", e);
                std::process::exit(1);
            }
        }

        // Main loop: read messages, send pings
        let _buf: Vec<u8> = Vec::with_capacity(65536);
        let mut heartbeat_tick: u32 = 0;
        let mut last_heartbeat = Instant::now();

        loop {
            tokio::select! {
                // Read from server
                result = reader.read_exact(&mut len_buf) => {
                    match result {
                        Ok(_) => {
                            let msg_len = u32::from_le_bytes(len_buf) as usize;
                            let mut msg_buf = vec![0u8; msg_len];
                            if reader.read_exact(&mut msg_buf).await.is_err() {
                                break;
                            }
                            match deserialize_msg(&msg_buf) {
                                 Ok(NetworkMessage::Pong(pong)) => {
                                     self.last_rtt_ms = pong.rtt_ms;
                                     self.server_tick = pong.server_tick;
                                     self.ping_count += 1;
                                     println!("[PONG] RTT={}ms server_tick={} (ping #{})", pong.rtt_ms, pong.server_tick, self.ping_count);
                                 }

                                Ok(NetworkMessage::Heartbeat(hb)) => {
                                    self.server_tick = hb.tick;
                                }
                                Ok(NetworkMessage::WorldSnapshot(snapshot)) => {
                                    self.server_tick = snapshot.tick;
                                    info!("[Headless] Snapshot tick={} entities={}", snapshot.tick, snapshot.entities.len());
                                }
                                Ok(NetworkMessage::Disconnect) => {
                                    info!("[Headless] Server disconnected us");
                                    break;
                                }
                                Ok(other) => {
                                    info!("[Headless] Received: {:?}", other);
                                }
                                Err(e) => {
                                    warn!("[Headless] Deserialize error: {}", e);
                                }
                            }
                        }
                        Err(e) => {
                            info!("[Headless] Read error: {}", e);
                            break;
                        }
                    }
                }

                // Send pings every 2 seconds
                _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => {
                    if self.last_ping.elapsed().as_secs() >= 2 {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_millis() as u64;
                        let ping = Ping {
                            client_tick: self.server_tick,
                            timestamp_ms: now,
                        };
                        let msg = NetworkMessage::Ping(ping);
                        let data = serialize_msg(&msg);
                        if send_raw(&mut writer, &data).await.is_err() {
                            break;
                        }
                        println!("[PING] Sending ping tick={} ts={}", self.server_tick, now);
                        self.last_ping = Instant::now();
                    }
                }

                // Send heartbeats every 1 second
                _ = tokio::time::sleep(std::time::Duration::from_secs(1)) => {
                    if last_heartbeat.elapsed().as_secs() >= 1 {
                        heartbeat_tick += 1;
                        let server_time = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs_f64();
                        let hb = crate::protocol::Heartbeat {
                            tick: heartbeat_tick,
                            server_time,
                        };
                        let msg = NetworkMessage::Heartbeat(hb);
                        let data = serialize_msg(&msg);
                        if send_raw(&mut writer, &data).await.is_err() {
                            break;
                        }
                        last_heartbeat = Instant::now();
                    }
                }
            }
        }

        info!("[Headless] Disconnected. Total pings: {}", self.ping_count);
        if self.ping_count > 0 {
            println!("\n[Headless] Summary: {} pings sent, last RTT={}ms", self.ping_count, self.last_rtt_ms);
        }
    }

    /// Update the headless client simulation (legacy, unused)
    pub fn update(&mut self, _world: &mut cuii3d_ecs::world::World) {
        self.frame_count += 1;
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

impl Default for HeadlessClient {
    fn default() -> Self {
        Self::new()
    }
}
