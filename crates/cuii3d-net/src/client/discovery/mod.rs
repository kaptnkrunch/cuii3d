use std::net::UdpSocket;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct ServerEntry {
    pub address: String,
    pub name: String,
    pub mode: String,
    pub players: u32,
    pub max_players: u32,
    pub ping: u32,
    pub is_lan: bool,
    pub is_embedded: bool,
}

pub fn broadcast_discovery() {
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    socket.set_broadcast(true).unwrap();
    let message = b"Cuii3D_DISCOVER_V1";
    let _ = socket.send_to(message, "255.255.255.255:42424");
}

pub fn listen_for_servers() -> Vec<ServerEntry> {
    let socket = UdpSocket::bind("0.0.0.0:42424").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut buf = [0; 512];
    let mut found = vec![];

    while let Ok((size, addr)) = socket.recv_from(&mut buf) {
        if size > 0 && &buf[..size] == b"Cuii3D_DISCOVER_V1" {
            let entry = ServerEntry {
                address: addr.to_string(),
                name: "LAN Server".to_string(),
                mode: "TeamDeathmatch".to_string(),
                players: 2,
                max_players: 8,
                ping: 12,
                is_lan: true,
                is_embedded: false,
            };
            found.push(entry);
        }
    }
    found
}
