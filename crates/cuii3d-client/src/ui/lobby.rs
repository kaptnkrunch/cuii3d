//! Multiplayer Lobby UI
//!
//! Full lobby interface with player list, chat, ready status, and host controls.

use crate::ui::style::*;
use imgui::{Condition, Ui};

pub struct Player {
    pub name: String,
    pub ready: bool,
    pub is_host: bool,
}

pub struct MultiplayerLobby {
    pub visible: bool,
    is_host: bool,
    players: Vec<Player>,
    chat_messages: Vec<String>,
    chat_input: String,
    local_ready: bool,
    game_started: bool,
    alpha: f32,
}

impl MultiplayerLobby {
    pub fn new(is_host: bool) -> Self {
        Self {
            visible: true,
            is_host,
            players: vec![
                Player {
                    name: "You".to_string(),
                    ready: false,
                    is_host,
                },
                Player {
                    name: "Player2".to_string(),
                    ready: true,
                    is_host: false,
                },
                Player {
                    name: "Player3".to_string(),
                    ready: false,
                    is_host: false,
                },
            ],
            chat_messages: vec![
                "Welcome to the lobby!".to_string(),
                "Waiting for players...".to_string(),
            ],
            chat_input: String::new(),
            local_ready: false,
            game_started: false,
            alpha: 0.0,
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        if !self.visible || self.game_started {
            return;
        }

        let dt = ui.io().delta_time;
        self.alpha = (self.alpha + 4.0 * dt).min(1.0);

        let display_size = ui.io().display_size;
        let win_width = 800.0;
        let win_height = 600.0;
        let pos_x = (display_size[0] - win_width) / 2.0;
        let pos_y = (display_size[1] - win_height) / 2.0;

        ui.window("Multiplayer Lobby")
            .size([win_width, win_height], Condition::Always)
            .position([pos_x, pos_y], Condition::Always)
            .title_bar(false)
            .resizable(false)
            .build(|| {
                ui.dummy([0.0, 10.0]);
                ui.text_colored(
                    [
                        PATINA_GREEN[0],
                        PATINA_GREEN[1],
                        PATINA_GREEN[2],
                        self.alpha,
                    ],
                    "═══ Copper Patina Realm ═══",
                );
                ui.text_colored(
                    [1.0, 1.0, 1.0, self.alpha],
                    "Join a world or host your own!",
                );
                ui.separator();
                ui.dummy([0.0, 10.0]);

                // Two columns: Players | Chat
                ui.columns(2, "lobby_columns", true);

                // === Left Column: Player List ===
                ui.text_colored(
                    [
                        VIVID_ORANGE[0],
                        VIVID_ORANGE[1],
                        VIVID_ORANGE[2],
                        self.alpha,
                    ],
                    "Players",
                );
                ui.separator();

                for player in &self.players {
                    let status = if player.ready {
                        "✓ Ready"
                    } else {
                        "○ Not Ready"
                    };
                    let host_badge = if player.is_host { " [HOST]" } else { "" };
                    ui.text_colored(
                        [1.0, 1.0, 1.0, self.alpha],
                        &format!("{}{}: {}", host_badge, player.name, status),
                    );
                }

                ui.dummy([0.0, 20.0]);
                ui.separator();

                // Ready checkbox for local player
                ui.checkbox("I'm Ready", &mut self.local_ready);

                // Host controls
                if self.is_host {
                    ui.dummy([0.0, 10.0]);
                    let all_ready = self.players.iter().all(|p| p.ready || p.is_host);
                    if all_ready {
                        if ui.button_with_size("Start Game", [200.0, 40.0]) {
                            self.start_game();
                        }
                    } else {
                        ui.text_colored(
                            [1.0, 1.0, 1.0, self.alpha],
                            "Waiting for all players to be ready...",
                        );
                    }
                }

                ui.next_column();

                // === Right Column: Chat ===
                ui.text_colored(
                    [
                        VIVID_ORANGE[0],
                        VIVID_ORANGE[1],
                        VIVID_ORANGE[2],
                        self.alpha,
                    ],
                    "Chat",
                );
                ui.separator();

                // Chat messages
                for msg in &self.chat_messages {
                    ui.text_colored([1.0, 1.0, 1.0, self.alpha], msg);
                }

                ui.dummy([0.0, 10.0]);

                // Chat input
                ui.input_text("Message", &mut self.chat_input).build();
                if ui.button("Send") && !self.chat_input.is_empty() {
                    self.chat_messages.push(format!("You: {}", self.chat_input));
                    self.chat_input.clear();
                }

                ui.columns(1, "", false);
                ui.separator();

                // Leave button
                if ui.button("Leave Lobby") {
                    self.visible = false;
                }
            });
    }

    fn start_game(&mut self) {
        self.game_started = true;
        self.visible = false;
        log::info!("[Lobby] Game started by host!");
    }

    pub fn is_visible(&self) -> bool {
        self.visible && !self.game_started
    }
    pub fn hide(&mut self) {
        self.visible = false;
    }
    pub fn is_game_started(&self) -> bool {
        self.game_started
    }
}

impl Default for MultiplayerLobby {
    fn default() -> Self {
        Self::new(false)
    }
}
