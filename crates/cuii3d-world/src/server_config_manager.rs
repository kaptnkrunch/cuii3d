use cuii3d_gateway::config::ServerSettings;

pub fn default_server_settings() -> ServerSettings {
    ServerSettings {
        bind_address: "0.0.0.0:8080".to_string(),
        max_players: 64,
        tick_rate: cuii3d_gateway::config::TickRate::Standard,
        player_timeout: 30,
        heartbeat_interval_secs: 1,
        enable_lag_compensation: true,
        enable_delta_compression: true,
        snapshot_interval: 2,
        time_scale: 1.0,
        spawn_rate: 1.0,
        friendly_fire: false,
        round_time: 0,
        gravity: -9.81,
        physics_step: 0.016666667,
        enable_ccd: true,
        enable_anti_cheat: true,
        max_connections_per_ip: 3,
        ban_list_path: "data/ban_list.json".to_string(),
        map: "default".to_string(),
        mode: "FFA".to_string(),
        server_name: "Cuii3D Server".to_string(),
        password: None,
        region: "North America".to_string(),
    }
}
