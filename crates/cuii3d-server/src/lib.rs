//! RustEngine Server
//! 
//! Server framework with variable tick rate, authority validation,
//! replication broadcast, and interest management.

pub mod hosting;
pub mod p2p;
pub mod tick;
pub mod network;
pub mod server;
pub mod connection;
pub mod authority;
pub mod config;
pub mod gvs;
pub mod replication;
pub mod runtime_control;
pub mod lobby;
pub mod embedded;

pub use network::tcp_server::{TcpServer, ServerEvent, NetworkMessage};
pub use server::server_manager::{ServerManager, ServerStats, ServerCommand as MgrServerCommand};
pub use cuii3d_gateway::config::ServerSettings;
pub use runtime_control::{RuntimeController, ServerRuntimeConfig};