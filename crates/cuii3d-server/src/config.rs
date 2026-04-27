//! Server configuration settings.
//!
//! Centralizes all tunable parameters for the game server to avoid magic numbers
//! and enable runtime configuration loading.

use std::time::Duration;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    // --- Network Limits ---
    pub max_connections: usize,
    pub max_msg_bytes: usize,
    pub max_unreliable_msg_size: usize,

    // --- Rate Limiting ---
    pub rate_limit_window: Duration,
    pub rate_limit_max_msgs: u32,

    // --- Authority & Anti-Cheat ---
    pub world_bound_min: f32,
    pub world_bound_max: f32,
    pub max_player_speed: f32,

    // --- Synchronization ---
    pub max_history_frames: usize,
    pub default_max_inputs: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            max_connections: 256,
            max_msg_bytes: 65_536,
            max_unreliable_msg_size: 1024,
            rate_limit_window: Duration::from_secs(1),
            rate_limit_max_msgs: 120,
            world_bound_min: -327.68,
            world_bound_max: 327.67,
            max_player_speed: 50.0,
            max_history_frames: 128,
            default_max_inputs: 128,
        }
    }
}
