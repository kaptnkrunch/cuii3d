use tokio::runtime::Runtime;
use std::sync::{Arc, Mutex};
use crate::ServerSettings;
use crate::ServerManager;

pub struct EmbeddedServer {
    pub runtime: Arc<Runtime>,
    pub server: Arc<Mutex<ServerManager>>,
    pub local_address: String,
    pub is_running: bool,
}

impl EmbeddedServer {
    pub fn start() -> Self {
        let runtime = Arc::new(Runtime::new().unwrap_or_else(|e| {
            log::error!("Failed to create runtime: {:?}", e);
            panic!("Fatal: {:?}", e);
        }));
        let config = ServerSettings {
            bind_address: "127.0.0.1:0".to_string(),
            max_players: 8,
            tick_rate: cuii3d_gateway::config::TickRate::Standard,
            snapshot_interval: 2,
            heartbeat_interval_secs: 5,
            ..ServerSettings::default()
        };

        let server = Arc::new(Mutex::new(ServerManager::new(config)));
        let server_clone = server.clone();
        let rt_clone = runtime.clone();

        std::thread::spawn(move || {
            rt_clone.block_on(async {
                let mut srv = server_clone.lock().unwrap_or_else(|e| {
                    log::error!("Server manager mutex poisoned: {:?}", e);
                    panic!("Fatal: {:?}", e);
                });
                srv.run().await;
            });
        });

        let local_address = "127.0.0.1:0".to_string();

        Self {
            runtime,
            server,
            local_address,
            is_running: true,
        }
    }

    pub fn get_connect_address(&self) -> String {
        self.local_address.clone()
    }

    pub fn shutdown(&mut self) {
        self.is_running = false;
    }
}
