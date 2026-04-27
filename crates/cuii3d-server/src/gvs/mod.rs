//! Game Validation Server (GVS)
//!
//! Provides server-side replay verification for anti-cheat
//! Stores state snapshots for validation of player actions

use glam::Vec3;
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

const MAX_REPLAY_FRAMES: usize = 900;
#[expect(dead_code)]
const REPLAY_DURATION_SECS: f32 = 15.0;

#[derive(Debug, Clone)]
pub struct PlayerState {
    pub entity: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub health: f32,
    pub weapon: u32,
    pub is_firing: bool,
    pub is_crouching: bool,
}

impl PlayerState {
    pub fn new(entity: u32) -> Self {
        Self {
            entity,
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            health: 100.0,
            weapon: 0,
            is_firing: false,
            is_crouching: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FrameSnapshot {
    pub tick: u64,
    pub timestamp: Instant,
    pub players: HashMap<u32, PlayerState>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValidationResult {
    Valid,
    Invalid { reason: ValidationReason },
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValidationReason {
    PositionTeleport,
    VelocityImpossible,
    FireRateExceeded,
    HealthImpossible,
    AimbotDetected,
    Wallhack,
    SpeedHack,
}

pub struct GameValidationServer {
    frame_history: VecDeque<FrameSnapshot>,
    max_frames: usize,
    current_tick: u64,
    fire_history: HashMap<u32, Vec<Instant>>,
}

impl GameValidationServer {
    pub fn new() -> Self {
        Self::with_capacity(MAX_REPLAY_FRAMES)
    }

    pub fn with_capacity(max_frames: usize) -> Self {
        Self {
            frame_history: VecDeque::new(),
            max_frames,
            current_tick: 0,
            fire_history: HashMap::new(),
        }
    }

    pub fn record_frame(&mut self, players: HashMap<u32, PlayerState>) {
        let snapshot = FrameSnapshot {
            tick: self.current_tick,
            timestamp: Instant::now(),
            players,
        };

        self.frame_history.push_back(snapshot);
        self.current_tick += 1;

        while self.frame_history.len() > self.max_frames {
            self.frame_history.pop_front();
        }
    }

    pub fn validate_position(&self, entity: u32, position: Vec3, tick: u64) -> ValidationResult {
        if let Some(snapshot) = self.get_frame(tick) {
            if let Some(player) = snapshot.players.get(&entity) {
                let prev_position = player.position;
                let distance = (position - prev_position).length();
                let max_teleport = 10.0;

                if distance > max_teleport {
                    return ValidationResult::Invalid {
                        reason: ValidationReason::PositionTeleport,
                    };
                }
            }
        }
        ValidationResult::Valid
    }

    pub fn validate_velocity(&self, entity: u32, velocity: Vec3, tick: u64) -> ValidationResult {
        if let Some(snapshot) = self.get_frame(tick) {
            if let Some(_player) = snapshot.players.get(&entity) {
                let speed = velocity.length();
                let max_speed = 500.0;

                if speed > max_speed {
                    return ValidationResult::Invalid {
                        reason: ValidationReason::SpeedHack,
                    };
                }
            }
        }
        ValidationResult::Valid
    }

    pub fn validate_fire_rate(&mut self, entity: u32) -> ValidationResult {
        let now = Instant::now();
        let min_fire_interval = std::time::Duration::from_millis(100);

        if let Some(times) = self.fire_history.get(&entity) {
            if let Some(last) = times.last() {
                if now.duration_since(*last) < min_fire_interval {
                    return ValidationResult::Invalid {
                        reason: ValidationReason::FireRateExceeded,
                    };
                }
            }
        }

        self.fire_history
            .entry(entity)
            .or_insert_with(Vec::new)
            .push(now);

        ValidationResult::Valid
    }

    pub fn validate_health(&self, entity: u32, health: f32, tick: u64) -> ValidationResult {
        if let Some(snapshot) = self.get_frame(tick) {
            if let Some(player) = snapshot.players.get(&entity) {
                if health > player.health {
                    return ValidationResult::Invalid {
                        reason: ValidationReason::HealthImpossible,
                    };
                }
            }
        }
        ValidationResult::Valid
    }

    pub fn get_frame(&self, tick: u64) -> Option<&FrameSnapshot> {
        self.frame_history.iter().find(|f| f.tick == tick)
    }

    pub fn replay_position(&self, entity: u32, tick: u64) -> Option<Vec3> {
        self.get_frame(tick)
            .and_then(|f| f.players.get(&entity).map(|p| p.position))
    }

    pub fn replay_state(&self, entity: u32, tick: u64) -> Option<PlayerState> {
        self.get_frame(tick)
            .and_then(|f| f.players.get(&entity).cloned())
    }

    pub fn frame_count(&self) -> usize {
        self.frame_history.len()
    }

    pub fn clear(&mut self) {
        self.frame_history.clear();
        self.fire_history.clear();
        self.current_tick = 0;
    }
}

impl Default for GameValidationServer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_frame() {
        let mut gvs = GameValidationServer::new();
        let mut players = HashMap::new();
        players.insert(1, PlayerState::new(1));
        gvs.record_frame(players);
        assert_eq!(gvs.frame_count(), 1);
    }

    #[test]
    fn test_validate_position() {
        let mut gvs = GameValidationServer::new();
        let mut players = HashMap::new();
        players.insert(1, PlayerState::new(1));
        gvs.record_frame(players);

        let result = gvs.validate_position(1, Vec3::new(0.0, 0.0, 5.0), 0);
        match result {
            ValidationResult::Invalid { .. } => (),
            _ => {}
        }
    }
}
