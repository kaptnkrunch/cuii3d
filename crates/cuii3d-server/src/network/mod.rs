pub mod tcp_server;
pub mod udp;
pub mod handler;
pub mod dispatcher;

use rand::Rng;

pub use tcp_server::{TcpServer, ServerEvent, ServerCommand, NetworkMessage};
pub use handler::NetworkHandler;
pub use udp::{UdpTransport, UdpConnection, UdpError};
pub use dispatcher::NetworkDispatcher;

/// Generic serialization helper that logs errors and returns an empty Vec on failure.
pub fn serialize_message<T: serde::Serialize>(msg: &T, label: &str) -> Vec<u8> {
    match bincode::serialize(msg) {
        Ok(data) => data,
        Err(e) => {
            log::error!("Serialization failed for {}: {}", label, e);
            Vec::new()
        }
    }
}

/// Generic deserialization helper.
pub fn deserialize_message<'a, T: serde::Deserialize<'a>>(data: &'a [u8]) -> Result<T, String> {
    bincode::deserialize(data).map_err(|e| e.to_string())
}

/// Simulate packet loss and latency based on current network settings.
/// Returns `Ok(true)` if the packet was "dropped" and should not be sent.
pub async fn simulate_network_conditions(simulation: &std::sync::Arc<tokio::sync::Mutex<crate::network::tcp_server::NetworkSimulation>>) -> std::io::Result<bool> {
    // Simulation: Packet Loss
    {
        let sim = simulation.lock().await;
        if sim.packet_loss_rate > 0.0 && rand::thread_rng().gen::<f32>() < sim.packet_loss_rate {
            return Ok(true);
        }
    }

    // Simulation: Latency
    {
        let (latency, jitter) = {
            let sim = simulation.lock().await;
            (sim.latency_ms, sim.jitter_ms)
        };
        if latency > 0 || jitter > 0 {
            let jitter_offset = if jitter > 0 {
                rand::thread_rng().gen_range(0..jitter * 2) as i64 - jitter as i64
            } else {
                0
            };
            let total_delay = (latency as i64 + jitter_offset).max(0) as u64;
            tokio::time::sleep(std::time::Duration::from_millis(total_delay)).await;
        }
    }
    Ok(false)
}
