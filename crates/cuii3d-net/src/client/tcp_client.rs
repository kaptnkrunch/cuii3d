//! TCP Client - connects to server and handles message send/receive

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use log::{error, info, warn};
use crate::protocol::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::{interval, sleep};

#[derive(Debug, Clone)]
pub enum ClientEvent {
    Connected { player_id: u32, tick_rate: u32 },
    Disconnected { reason: String },
    Snapshot { snapshot: WorldSnapshot },
    EntityUpdate { update: EntityUpdate },
    EntitySpawned { spawn: EntitySpawned },
    EntityDespawned { despawn: EntityDespawned },
    Confirmation { confirmation: PlayerConfirmation },
    Heartbeat { tick: u32, server_time: f64 },
    Pong { rtt_ms: u32, server_tick: u32 },
    LobbyUpdate { update: LobbyUpdate },
}

#[derive(Debug, Clone)]
pub enum ClientCommand {
    Connect { address: SocketAddr, name: String },
    SendInput { input: PlayerInput },
    SendHeartbeat { tick: u32 },
    SendEntityUpdate { client_id: u32, update: EntityUpdate },
    SendPing { ping: Ping },
    Disconnect,
}

pub struct TcpClient {
    command_tx: mpsc::Sender<ClientCommand>,
    event_rx: Option<mpsc::Receiver<ClientEvent>>,
}

impl TcpClient {
    pub fn new() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel(256);
        let (event_tx, event_rx) = mpsc::channel(256);

        tokio::spawn(async move {
            Self::run(cmd_rx, event_tx).await;
        });

        TcpClient {
            command_tx: cmd_tx,
            event_rx: Some(event_rx),
        }
    }

    pub fn command_sender(&self) -> mpsc::Sender<ClientCommand> {
        self.command_tx.clone()
    }

    pub fn take_event_receiver(&mut self) -> Option<mpsc::Receiver<ClientEvent>> {
        self.event_rx.take()
    }

    pub fn server_address(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], 7777))
    }

    async fn run(
        mut command_rx: mpsc::Receiver<ClientCommand>,
        event_tx: mpsc::Sender<ClientEvent>,
    ) {
        let mut last_address = None;
        let mut last_name = None;

        loop {
            if last_address.is_none() {
                match command_rx.recv().await {
                    Some(ClientCommand::Connect { address, name }) => {
                        last_address = Some(address);
                        last_name = Some(name);
                    }
                    Some(_) => {
                        error!("Client must connect first");
                        continue;
                    }
                    None => return,
                }
            }

             let address = match last_address {
                 Some(addr) => addr,
                 None => continue,
             };
             let name = match last_name.as_ref() {
                 Some(n) => n.clone(),
                 None => continue,
             };


            info!("Connecting to {}...", address);
            match TcpStream::connect(address).await {
                Ok(stream) => {
                    info!("Connected to {}", address);
                    let (reader, mut writer) = stream.into_split();

                    let connect = ConnectRequest {
                        protocol_version: 1,
                        player_name: name.clone(),
                    };
                    let msg = NetworkMessage::ConnectRequest(connect);
                    let data = serialize_msg(&msg);
                    if let Err(e) = send_raw(&mut writer, &data).await {
                        let _ = event_tx.send(ClientEvent::Disconnected {
                            reason: format!("Failed to send connect: {}", e),
                        }).await;
                        continue;
                    }

                    let reader_tx = event_tx.clone();
                    let reader_handle = tokio::spawn(async move {
                        Self::reader_loop(reader, reader_tx).await;
                    });
                    tokio::pin!(reader_handle);

                    let mut heartbeat_interval = interval(Duration::from_secs(1));
                    let mut disconnected = false;

                    loop {
                        tokio::select! {
                            cmd = command_rx.recv() => {
                                match cmd {
                                    Some(ClientCommand::SendInput { input }) => {
                                        let msg = NetworkMessage::PlayerInput(input);
                                        let data = serialize_msg(&msg);
                                        if let Err(e) = send_raw(&mut writer, &data).await {
                                            warn!("Failed to send input: {}", e);
                                            disconnected = true;
                                        }
                                    }
                                    Some(ClientCommand::SendHeartbeat { tick }) => {
                                        let server_time = std::time::SystemTime::now()
                                            .duration_since(std::time::UNIX_EPOCH)
                                            .unwrap_or_default()
                                            .as_secs_f64();
                                        let msg = NetworkMessage::Heartbeat(Heartbeat { tick, server_time });
                                        let data = serialize_msg(&msg);
                                        if let Err(e) = send_raw(&mut writer, &data).await {
                                            warn!("Failed to send heartbeat: {}", e);
                                            disconnected = true;
                                        }
                                    }
                                    Some(ClientCommand::SendEntityUpdate { client_id: _, update }) => {
                                        let msg = NetworkMessage::EntityUpdate(update);
                                        let data = serialize_msg(&msg);
                                        if let Err(e) = send_raw(&mut writer, &data).await {
                                            warn!("Failed to send entity update: {}", e);
                                            disconnected = true;
                                        }
                                    }
                                    Some(ClientCommand::SendPing { ping }) => {
                                        let msg = NetworkMessage::Ping(ping);
                                        let data = serialize_msg(&msg);
                                        if let Err(e) = send_raw(&mut writer, &data).await {
                                            warn!("Failed to send ping: {}", e);
                                            disconnected = true;
                                        }
                                    }
                                    Some(ClientCommand::Disconnect) => {
                                        let msg = NetworkMessage::Disconnect;
                                        let data = serialize_msg(&msg);
                                        let _ = send_raw(&mut writer, &data).await;
                                        disconnected = true;
                                    }
                                    Some(ClientCommand::Connect { address, name }) => {
                                        last_address = Some(address);
                                        last_name = Some(name);
                                        disconnected = true;
                                    }
                                    None => return,
                                }
                            }
                            _ = heartbeat_interval.tick() => {
                                let server_time = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_secs_f64();
                                let msg = NetworkMessage::Heartbeat(Heartbeat {
                                    tick: 0,
                                    server_time,
                                });
                                let data = serialize_msg(&msg);
                                if let Err(e) = send_raw(&mut writer, &data).await {
                                    warn!("Failed to send auto-heartbeat: {}", e);
                                    disconnected = true;
                                }
                            }
                            _ = &mut reader_handle => {
                                disconnected = true;
                            }
                        }

                        if disconnected {
                            break;
                        }
                    }

                    reader_handle.abort();
                    let _ = event_tx.send(ClientEvent::Disconnected {
                        reason: "Connection lost".to_string(),
                    }).await;
                    sleep(Duration::from_secs(2)).await;
                }
                Err(e) => {
                    let _ = event_tx.send(ClientEvent::Disconnected {
                        reason: format!("Connection failed: {}", e),
                    }).await;
                    sleep(Duration::from_secs(2)).await;
                }
            }
        }
    }

    async fn reader_loop(
        mut reader: tokio::net::tcp::OwnedReadHalf,
        event_tx: mpsc::Sender<ClientEvent>,
    ) {
        let mut buf = Vec::with_capacity(65536);

        loop {
            let mut len_buf = [0u8; 4];
            match reader.read_exact(&mut len_buf).await {
                Ok(_) => {}
                Err(e) => {
                    if e.kind() != io::ErrorKind::UnexpectedEof {
                        warn!("Server read error: {}", e);
                    }
                    break;
                }
            }

            let msg_len = u32::from_le_bytes(len_buf) as usize;
            if msg_len == 0 || msg_len > 65536 {
                warn!("Invalid message length from server: {}", msg_len);
                break;
            }

            buf.resize(msg_len, 0);
            match reader.read_exact(&mut buf).await {
                Ok(_) => {}
                Err(e) => {
                    warn!("Server message read error: {}", e);
                    break;
                }
            }

            match deserialize_msg(&buf) {
                Ok(msg) => {
                    match msg {
                        NetworkMessage::ConnectResponse(resp) => {
                            if resp.accepted {
                                info!("Server accepted connection, player_id={}", resp.player_id);
                                let _ = event_tx.send(ClientEvent::Connected {
                                    player_id: resp.player_id,
                                    tick_rate: resp.tick_rate,
                                }).await;
                            } else {
                                let _ = event_tx.send(ClientEvent::Disconnected {
                                    reason: "Server rejected connection".to_string(),
                                }).await;
                                break;
                            }
                        }
                        NetworkMessage::WorldSnapshot(snapshot) => {
                            let _ = event_tx.send(ClientEvent::Snapshot { snapshot }).await;
                        }
                        NetworkMessage::EntityUpdate(update) => {
                            let _ = event_tx.send(ClientEvent::EntityUpdate { update }).await;
                        }
                        NetworkMessage::PlayerConfirmation(confirmation) => {
                            let _ = event_tx.send(ClientEvent::Confirmation { confirmation }).await;
                        }
                        NetworkMessage::Heartbeat(heartbeat) => {
                            let _ = event_tx.send(ClientEvent::Heartbeat {
                                tick: heartbeat.tick,
                                server_time: heartbeat.server_time,
                            }).await;
                        }
                        NetworkMessage::EntitySpawned(spawn) => {
                            let _ = event_tx.send(ClientEvent::EntitySpawned { spawn }).await;
                        }
                        NetworkMessage::EntityDespawned(despawn) => {
                            let _ = event_tx.send(ClientEvent::EntityDespawned { despawn }).await;
                        }
                        NetworkMessage::Disconnect => {
                            info!("Server disconnected us");
                            break;
                        }
                        NetworkMessage::Pong(pong) => {
                            let _ = event_tx.send(ClientEvent::Pong {
                                rtt_ms: pong.rtt_ms,
                                server_tick: pong.server_tick,
                            }).await;
                        }
                        NetworkMessage::LobbyUpdate(update) => {
                            let _ = event_tx.send(ClientEvent::LobbyUpdate { update }).await;
                        }
                        _ => {
                            warn!("Unexpected message from server: {:?}", msg);
                        }
                    }
                }
                Err(e) => {
                    warn!("Server deserialize error: {}", e);
                }
            }
        }
    }
}

impl Default for TcpClient {
    fn default() -> Self {
        Self::new()
    }
}

fn serialize_msg(msg: &NetworkMessage) -> Vec<u8> {
    bincode::serialize(msg).unwrap_or_default()
}

fn deserialize_msg(data: &[u8]) -> Result<NetworkMessage, String> {
    bincode::deserialize(data).map_err(|e| e.to_string())
}

async fn send_raw(
    writer: &mut tokio::net::tcp::OwnedWriteHalf,
    data: &[u8],
) -> io::Result<()> {
    let len = (data.len() as u32).to_le_bytes();
    writer.write_all(&len).await?;
    writer.write_all(data).await?;
    writer.flush().await?;
    Ok(())
}
