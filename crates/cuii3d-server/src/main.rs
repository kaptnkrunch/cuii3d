use clap::Parser;
use cuii3d_server::server::server_manager::ServerManager;
use cuii3d_server::ServerSettings;
use log::error;
use std::net::SocketAddr;

#[derive(Parser, Debug)]
#[command(name = "cuii3d-server")]
#[command(about = "Cuii3D Dedicated Server")]
struct CliArgs {
    /// Port to listen on
    #[arg(short, long, default_value_t = 7777)]
    port: u16,

    /// Bind address
    #[arg(long, default_value = "0.0.0.0")]
    bind: String,

    /// Server tick rate (10-240 Hz)
    #[arg(short, long, default_value_t = 60)]
    tick: u32,

    /// Snapshot broadcast interval (in ticks). Must be >= 1.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(1..))]
    snapshot_interval: u32,

    /// Maximum number of players
    #[arg(short, long, default_value_t = 64)]
    max_players: u32,

    /// Heartbeat interval in seconds
    #[arg(long, default_value_t = 1)]
    heartbeat: u64,

    /// Log level (trace, debug, info, warn, error)
    #[arg(short, long, default_value = "info")]
    log: String,

    /// World map to load
    #[arg(long, default_value = "default")]
    map: String,

    /// Game mode (e.g., FFA, TDM, Control)
    #[arg(long, default_value = "FFA")]
    mode: String,

    /// Public name of the server
    #[arg(long, default_value = "Cuii3D Server")]
    servername: String,

    /// Optional server password
    #[arg(long)]
    password: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = CliArgs::parse();

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(&args.log)).init();

    let _bind_address: SocketAddr = match format!("{}:{}", args.bind, args.port).parse() {
        Ok(addr) => addr,
        Err(_e) => {
            error!("Invalid bind address {}:{}", args.bind, args.port);
            std::process::exit(1);
        }
    };

    let config = ServerSettings {
        bind_address: format!("{}:{}", args.bind, args.port),
        tick_rate: match args.tick {
            30 => cuii3d_gateway::config::TickRate::Slow,
            128 => cuii3d_gateway::config::TickRate::Fast,
            _ => cuii3d_gateway::config::TickRate::Standard,
        },
        snapshot_interval: args.snapshot_interval,
        max_players: args.max_players,
        heartbeat_interval_secs: args.heartbeat as u32,
        map: args.map,
        mode: args.mode,
        server_name: args.servername,
        password: args.password,
        ..ServerSettings::default()
    };

    let mut server = ServerManager::new(config);

    if let Err(e) = server.init().await {
        error!("Failed to initialize server: {}", e);
        std::process::exit(1);
    }

    server.run().await;
}
