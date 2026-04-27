//! Runtime control system for dynamic server parameter adjustment.
//!
//! Provides runtime modification of game parameters without server restart.
//!
//! // Rust guideline compliant 2026-02-21

use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Runtime configuration mirroring key GameConfig fields.
#[derive(Debug, Clone)]
pub struct ServerRuntimeConfig {
    pub time_scale: f32,
    pub gravity: f32,
    pub spawn_rate_multiplier: f32,
}

impl Default for ServerRuntimeConfig {
    fn default() -> Self {
        Self {
            time_scale: 1.0,
            gravity: -9.81,
            spawn_rate_multiplier: 1.0,
        }
    }
}

/// Banned player entry with optional expiration.
#[derive(Debug, Clone)]
pub struct BanEntry {
    pub client_id: u32,
    pub reason: Option<String>,
    pub banned_at: std::time::SystemTime,
    pub expires_at: Option<std::time::SystemTime>,
}

impl BanEntry {
    pub fn new(client_id: u32) -> Self {
        Self {
            client_id,
            reason: None,
            banned_at: std::time::SystemTime::now(),
            expires_at: None,
        }
    }

    pub fn with_reason(mut self, reason: &str) -> Self {
        self.reason = Some(reason.to_string());
        self
    }

    pub fn with_expiration(mut self, duration_secs: u64) -> Self {
        self.expires_at = Some(
            std::time::SystemTime::now() + std::time::Duration::from_secs(duration_secs)
        );
        self
    }

    pub fn is_expired(&self) -> bool {
        if let Some(expires) = self.expires_at {
            expires < std::time::SystemTime::now()
        } else {
            false
        }
    }
}

/// Server runtime controller for dynamic parameter adjustment.
#[derive(Debug, Clone)]
pub struct RuntimeController {
    config: Arc<RwLock<ServerRuntimeConfig>>,
    banned_players: Arc<RwLock<HashSet<u32>>>,
    ban_entries: Arc<RwLock<HashMap<u32, BanEntry>>>,
}

impl Default for RuntimeController {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeController {
    pub fn new() -> Self {
        Self {
            config: Arc::new(RwLock::new(ServerRuntimeConfig::default())),
            banned_players: Arc::new(RwLock::new(HashSet::new())),
            ban_entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn config(&self) -> Arc<RwLock<ServerRuntimeConfig>> {
        self.config.clone()
    }

    /// Set the simulation time scale (0.0 to 10.0).
    ///
    /// Values:
    /// - 0.0 = paused
    /// - 1.0 = normal speed
    /// - 2.0 = double speed
    /// - Values > 1.0 may cause physics issues
    pub async fn set_time_scale(&self, scale: f32) -> Result<f32, &'static str> {
        if !(0.0..=10.0).contains(&scale) {
            return Err("Time scale must be between 0.0 and 10.0");
        }
        let mut config = self.config.write().await;
        config.time_scale = scale;
        log::info!("Time scale set to {}", scale);
        Ok(scale)
    }

    /// Get current time scale.
    pub async fn get_time_scale(&self) -> f32 {
        self.config.read().await.time_scale
    }

    /// Set the gravity value in m/s².
    pub async fn set_gravity(&self, gravity: f32) -> f32 {
        let mut config = self.config.write().await;
        config.gravity = gravity;
        log::info!("Gravity set to {} m/s²", gravity);
        gravity
    }

    /// Get current gravity value.
    pub async fn get_gravity(&self) -> f32 {
        self.config.read().await.gravity
    }

    /// Set the spawn rate multiplier (0.0 to 10.0).
    ///
    /// Affects NPC/item spawn rates.
    pub async fn set_spawn_rate(&self, multiplier: f32) -> Result<f32, &'static str> {
        if !(0.0..=10.0).contains(&multiplier) {
            return Err("Spawn rate must be between 0.0 and 10.0");
        }
        let mut config = self.config.write().await;
        config.spawn_rate_multiplier = multiplier;
        log::info!("Spawn rate multiplier set to {}", multiplier);
        Ok(multiplier)
    }

    /// Get current spawn rate multiplier.
    pub async fn get_spawn_rate(&self) -> f32 {
        self.config.read().await.spawn_rate_multiplier
    }

    /// Kick a player by client ID.
    pub async fn kick_player(&self, client_id: u32) -> bool {
        let mut banned = self.banned_players.write().await;
        let was_present = banned.remove(&client_id);
        log::info!("Player {} kicked", client_id);
        was_present
    }

    /// Ban a player by client ID.
    pub async fn ban_player(&self, client_id: u32) {
        let mut banned = self.banned_players.write().await;
        banned.insert(client_id);
        
        let mut entries = self.ban_entries.write().await;
        entries.insert(client_id, BanEntry::new(client_id));
        
        log::info!("Player {} banned", client_id);
    }

    /// Ban a player with a reason.
    pub async fn ban_player_with_reason(&self, client_id: u32, reason: &str) {
        let mut banned = self.banned_players.write().await;
        banned.insert(client_id);
        
        let mut entries = self.ban_entries.write().await;
        entries.insert(client_id, BanEntry::new(client_id).with_reason(reason));
        
        log::info!("Player {} banned: {}", client_id, reason);
    }

    /// Ban a player with expiration.
    pub async fn ban_player_temporary(&self, client_id: u32, duration_secs: u64, reason: Option<&str>) {
        let mut banned = self.banned_players.write().await;
        banned.insert(client_id);
        
        let mut entries = self.ban_entries.write().await;
        let entry = match reason {
            Some(r) => BanEntry::new(client_id).with_reason(r).with_expiration(duration_secs),
            None => BanEntry::new(client_id).with_expiration(duration_secs),
        };
        entries.insert(client_id, entry);
        
        log::info!("Player {} temporarily banned for {} seconds", client_id, duration_secs);
    }

    /// Unban a player.
    pub async fn unban_player(&self, client_id: u32) -> bool {
        let mut banned = self.banned_players.write().await;
        let mut entries = self.ban_entries.write().await;
        
        banned.remove(&client_id);
        entries.remove(&client_id);
        
        log::info!("Player {} unbanned", client_id);
        true
    }

    /// Check if a player is banned.
    pub async fn is_banned(&self, client_id: u32) -> bool {
        let banned = self.banned_players.read().await;
        banned.contains(&client_id)
    }

    /// Clean up expired bans.
    pub async fn cleanup_expired_bans(&self) -> usize {
        let mut entries = self.ban_entries.write().await;
        let mut banned = self.banned_players.write().await;
        
        let expired: Vec<u32> = entries
            .values()
            .filter(|e| e.is_expired())
            .map(|e| e.client_id)
            .collect();
        
        let count = expired.len();
        for client_id in expired {
            entries.remove(&client_id);
            banned.remove(&client_id);
        }
        
        if count > 0 {
            log::info!("Cleaned up {} expired bans", count);
        }
        
        count
    }

    /// Get all banned player IDs.
    pub async fn get_banned_players(&self) -> Vec<u32> {
        let banned = self.banned_players.read().await;
        banned.iter().copied().collect()
    }

    /// Get ban entry details for a player.
    pub async fn get_ban_entry(&self, client_id: u32) -> Option<BanEntry> {
        let entries = self.ban_entries.read().await;
        entries.get(&client_id).cloned()
    }
}

// Additional imports needed
use std::collections::HashMap;
