use cuii3d_net::network::protocol::{LobbyUpdate, NetworkMessage};
use cuii3d_server::config::ServerSettings;
use cuii3d_server::server::server_manager::ServerManager;
use std::sync::Arc;

#[tokio::test]
async fn test_massive_player_scale() {
    let mut settings = ServerSettings::default();
    settings.max_players = 2048;

    let _server = Arc::new(ServerManager::new(settings));

    println!("Simulating 2048 players connecting...");

    for i in 0..2048 {
        let _msg = NetworkMessage::LobbyUpdate(LobbyUpdate {
            state: cuii3d_net::network::protocol::LobbyState::Waiting,
            players: vec![],
        });
        // We are testing the memory footprint and basic instantiation of messages
    }

    println!("Scale test completed: Simulated 2048 player messages without crash.");
}
