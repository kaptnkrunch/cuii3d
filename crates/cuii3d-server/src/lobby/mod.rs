//! Lobby system for managing player readiness and game state transitions.

use cuii3d_net::protocol::{LobbyPlayer, LobbyState, LobbyUpdate};
use std::collections::HashMap;

/// Manages the pre-game lobby state, player readiness, and team assignments.
///
/// This component handles the transition from server startup to active gameplay.
#[derive(Debug)]
pub struct Lobby {
    state: LobbyState,
    players: HashMap<u32, LobbyPlayer>,
    host_id: Option<u32>,
}

impl Lobby {
    /// Creates a new lobby in the `Waiting` state.
    pub fn new() -> Self {
        Self {
            state: LobbyState::Waiting,
            players: HashMap::new(),
            host_id: None,
        }
    }

    /// Adds a player to the lobby.
    ///
    /// If the lobby is empty, the first player becomes the host.
    pub fn add_player(&mut self, client_id: u32, name: String) {
        if self.host_id.is_none() {
            self.host_id = Some(client_id);
        }

        let player = LobbyPlayer {
            client_id,
            name,
            is_ready: false,
            is_host: Some(client_id) == self.host_id,
        };

        self.players.insert(client_id, player);
        self.update_state();
    }

    /// Removes a player from the lobby.
    ///
    /// If the host leaves, the next available player becomes the host.
    pub fn remove_player(&mut self, client_id: u32) {
        self.players.remove(&client_id);

        if Some(client_id) == self.host_id {
            self.host_id = self.players.keys().next().cloned();
            // Update host status for the new host
            if let Some(new_host_id) = self.host_id {
                if let Some(player) = self.players.get_mut(&new_host_id) {
                    player.is_host = true;
                }
            }
        }

        self.update_state();
    }

    /// Toggles a player's ready status.
    pub fn set_ready(&mut self, client_id: u32, ready: bool) {
        if let Some(player) = self.players.get_mut(&client_id) {
            player.is_ready = ready;
        }
        self.update_state();
    }

    /// Requests a transition to the `Starting` state.
    ///
    /// Only the host can start the game.
    pub fn start_game(&mut self, client_id: u32) -> Result<(), String> {
        if Some(client_id) != self.host_id {
            return Err("Only the host can start the game".to_string());
        }

        if self.players.is_empty() {
            return Err("Cannot start game with no players".to_string());
        }

        self.state = LobbyState::Starting;
        Ok(())
    }

    /// Transitions the lobby to the `InGame` state.
    pub fn transition_to_game(&mut self) {
        self.state = LobbyState::InGame;
    }

    /// Evaluates the lobby state based on player readiness.
    fn update_state(&mut self) {
        if self.players.is_empty() {
            self.state = LobbyState::Waiting;
            return;
        }

        if self.state == LobbyState::Starting || self.state == LobbyState::InGame {
            return; // Don't override transition states
        }

        let all_ready = self.players.values().all(|p| p.is_ready);
        let any_ready = self.players.values().any(|p| p.is_ready);

        if all_ready {
            self.state = LobbyState::ReadyCheck;
        } else if any_ready {
            self.state = LobbyState::ReadyCheck;
        } else {
            self.state = LobbyState::Waiting;
        }
    }

    /// Generates a `LobbyUpdate` packet for broadcasting.
    pub fn get_update(&self) -> LobbyUpdate {
        LobbyUpdate {
            state: self.state,
            players: self.players.values().cloned().collect(),
        }
    }

    /// Returns the current lobby state.
    pub fn state(&self) -> LobbyState {
        self.state
    }

    /// Returns true if the game has started.
    pub fn is_in_game(&self) -> bool {
        self.state == LobbyState::InGame
    }
}

// Rust guideline compliant 2026-02-21

#[cfg(test)]
mod tests {
    use super::*;
    use cuii3d_net::protocol::LobbyState;

    #[test]
    fn test_lobby_lifecycle() {
        let mut lobby = Lobby::new();
        assert_eq!(lobby.state(), LobbyState::Waiting);

        lobby.add_player(1, "Player 1".to_string());
        assert_eq!(lobby.state(), LobbyState::Waiting);

        lobby.set_ready(1, true);
        assert_eq!(lobby.state(), LobbyState::ReadyCheck);

        lobby.add_player(2, "Player 2".to_string());
        assert_eq!(lobby.state(), LobbyState::ReadyCheck);

        lobby.set_ready(2, true);
        assert_eq!(lobby.state(), LobbyState::ReadyCheck);

        // Host (Player 1) starts the game
        lobby
            .start_game(1)
            .expect("Host should be able to start game");
        assert_eq!(lobby.state(), LobbyState::Starting);

        // Non-host (Player 2) cannot start the game
        let res = lobby.start_game(2);
        assert!(res.is_err());

        // Transition to game
        lobby.transition_to_game();
        assert_eq!(lobby.state(), LobbyState::InGame);
        assert!(lobby.is_in_game());
    }

    #[test]
    fn test_host_migration() {
        let mut lobby = Lobby::new();
        lobby.add_player(1, "Player 1".to_string());
        lobby.add_player(2, "Player 2".to_string());

        // Player 1 is host
        let update = lobby.get_update();
        let p1 = update.players.iter().find(|p| p.client_id == 1).unwrap();
        assert!(p1.is_host);

        // Host leaves
        lobby.remove_player(1);

        // Player 2 should now be host
        let update = lobby.get_update();
        let p2 = update.players.iter().find(|p| p.client_id == 2).unwrap();
        assert!(p2.is_host);
    }
}
