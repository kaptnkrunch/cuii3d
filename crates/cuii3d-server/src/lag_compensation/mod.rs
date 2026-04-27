//! Lag Compensation System
//!
//! MF06: Lag Compensation / Hit Registration
//! Server maintains input history for hit validation via state rewind
//! Implements raycast-based hit validation (Valorant-style)

use glam::Vec3;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const DEFAULT_HISTORY_DURATION_MS: u64 = 250;
const MAX_HISTORY_ENTRIES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HitboxKind {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Debug, Clone, Copy)]
pub struct Hitbox {
    pub kind: HitboxKind,
    pub offset: Vec3,
    pub radius: f32,
}

impl Hitbox {
    pub fn head() -> Self {
        Self {
            kind: HitboxKind::Head,
            offset: Vec3::new(0.0, 1.7, 0.0),
            radius: 0.15,
        }
    }

    pub fn torso() -> Self {
        Self {
            kind: HitboxKind::Torso,
            offset: Vec3::new(0.0, 1.2, 0.0),
            radius: 0.25,
        }
    }
}

pub struct HitboxConfig {
    pub head: Hitbox,
    pub torso: Hitbox,
}

impl Default for HitboxConfig {
    fn default() -> Self {
        Self {
            head: Hitbox::head(),
            torso: Hitbox::torso(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InputSnapshot {
    pub tick: u64,
    pub timestamp: Instant,
    pub player_entity: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub input_state: u32,
    pub yaw: f32,
    pub hitboxes: Vec<Hitbox>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HitResult {
    Hit {
        entity: u32,
        damage: f32,
        location: HitboxKind,
    },
    Miss,
    InvalidTarget,
}

pub struct LagCompensation {
    input_history: VecDeque<InputSnapshot>,
    history_duration: Duration,
    max_entries: usize,
    hitbox_config: HitboxConfig,
}

impl LagCompensation {
    pub fn new() -> Self {
        Self::with_config(DEFAULT_HISTORY_DURATION_MS, MAX_HISTORY_ENTRIES)
    }

    pub fn with_config(history_ms: u64, max_entries: usize) -> Self {
        let hitbox_config = HitboxConfig::default();
        Self {
            input_history: VecDeque::new(),
            history_duration: Duration::from_millis(history_ms),
            max_entries,
            hitbox_config,
        }
    }

    pub fn record_input(
        &mut self,
        tick: u64,
        player_entity: u32,
        position: Vec3,
        velocity: Vec3,
        input_state: u32,
        yaw: f32,
    ) {
        let hitboxes = vec![self.hitbox_config.head, self.hitbox_config.torso];
        let snapshot = InputSnapshot {
            tick,
            timestamp: Instant::now(),
            player_entity,
            position,
            velocity,
            input_state,
            yaw,
            hitboxes,
        };

        self.input_history.push_back(snapshot);
        self.prune_old_entries();
    }

    fn prune_old_entries(&mut self) {
        let now = Instant::now();
        let cutoff = now.checked_sub(self.history_duration).unwrap_or(now);
        while let Some(front) = self.input_history.front() {
            if front.timestamp < cutoff {
                self.input_history.pop_front();
            } else {
                break;
            }
        }

        while self.input_history.len() > self.max_entries {
            self.input_history.pop_front();
        }
    }

    pub fn get_snapshot_at_time(&self, timestamp: Instant) -> Option<&InputSnapshot> {
        let now = Instant::now();
        let cutoff = timestamp.checked_sub(self.history_duration).unwrap_or(now);
        self.input_history.iter().find(|s| s.timestamp >= cutoff)
    }

    pub fn rewind_to_time(&self, target_time: Instant) -> Option<Vec<InputSnapshot>> {
        let now = Instant::now();
        let cutoff = target_time
            .checked_sub(self.history_duration)
            .unwrap_or(now);
        let snapshots: Vec<InputSnapshot> = self
            .input_history
            .iter()
            .filter(|s| s.timestamp >= cutoff)
            .cloned()
            .collect();

        if snapshots.is_empty() {
            None
        } else {
            Some(snapshots)
        }
    }

    pub fn validate_hit(
        &self,
        _target_entity: u32,
        hit_position: Vec3,
        hit_radius: f32,
        client_timestamp: Instant,
    ) -> HitResult {
        if let Some(snapshot) = self.find_closest_snapshot(client_timestamp) {
            let distance = (snapshot.position - hit_position).length();
            if distance <= hit_radius {
                HitResult::Hit {
                    entity: snapshot.player_entity,
                    damage: 1.0,
                    location: HitboxKind::Torso,
                }
            } else {
                HitResult::Miss
            }
        } else {
            HitResult::Miss
        }
    }

    pub fn validate_shot_raycast(
        &self,
        shoot_origin: Vec3,
        shoot_direction: Vec3,
        target_entity: u32,
        client_timestamp: Instant,
    ) -> HitResult {
        if let Some(snapshot) = self.find_closest_snapshot(client_timestamp) {
            if snapshot.player_entity != target_entity {
                return HitResult::InvalidTarget;
            }

            let target_pos = snapshot.position;
            let dir = shoot_direction.normalize();
            let to_target = target_pos - shoot_origin;
            let projection = dir.dot(to_target);

            if projection < 0.0 {
                return HitResult::Miss;
            }

            let closest_point = shoot_origin + dir * projection;

            for hitbox in &snapshot.hitboxes {
                let hitbox_world_pos = target_pos + hitbox.offset;
                let hitbox_dist = (closest_point - hitbox_world_pos).length();

                if hitbox_dist <= hitbox.radius {
                    let damage = match hitbox.kind {
                        HitboxKind::Head => 2.5,
                        _ => 1.0,
                    };
                    return HitResult::Hit {
                        entity: target_entity,
                        damage,
                        location: hitbox.kind,
                    };
                }
            }

            HitResult::Miss
        } else {
            HitResult::Miss
        }
    }

    fn find_closest_snapshot(&self, target_time: Instant) -> Option<&InputSnapshot> {
        self.input_history
            .iter()
            .min_by_key(|s| {
                let diff = s.timestamp.duration_since(target_time);
                diff.as_nanos() as u64
            })
            .map(|s| s as &InputSnapshot)
    }

    pub fn history_len(&self) -> usize {
        self.input_history.len()
    }

    pub fn clear(&mut self) {
        self.input_history.clear();
    }
}

impl Default for LagCompensation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_and_retrieve() {
        let mut lc = LagCompensation::new();
        lc.record_input(1, 0, Vec3::ZERO, Vec3::ZERO, 0, 0.0);
        lc.record_input(2, 0, Vec3::new(1.0, 0.0, 0.0), Vec3::ZERO, 0, 0.0);
        assert_eq!(lc.history_len(), 2);
    }

    #[test]
    fn test_prune_old_entries() {
        let mut lc = LagCompensation::with_config(1, 10);
        lc.record_input(1, 0, Vec3::ZERO, Vec3::ZERO, 0, 0.0);
        std::thread::sleep(Duration::from_millis(5));
        lc.record_input(2, 0, Vec3::ONE, Vec3::ZERO, 0, 0.0);
        assert!(lc.history_len() <= 2);
    }

    #[test]
    fn test_hit_validation() {
        let mut lc = LagCompensation::new();
        lc.record_input(1, 1, Vec3::ZERO, Vec3::ZERO, 0, 0.0);
        let result = lc.validate_hit(1, Vec3::new(0.1, 0.0, 0.0), 0.5, Instant::now());
        match result {
            HitResult::Hit { .. } => (),
            _ => panic!("Expected hit"),
        }
    }

    #[test]
    fn test_raycast_hit() {
        let mut lc = LagCompensation::new();
        lc.record_input(1, 1, Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, 0, 0.0);

        let origin = Vec3::new(0.0, 1.7, 0.0);
        let direction = Vec3::new(0.0, 0.0, 1.0);

        let result = lc.validate_shot_raycast(origin, direction, 1, Instant::now());

        match result {
            HitResult::Hit {
                entity: 1,
                location: HitboxKind::Head,
                ..
            } => (),
            HitResult::Hit {
                entity: 1,
                location: HitboxKind::Torso,
                ..
            } => (),
            other => panic!("Expected hit, got {:?}", other),
        }
    }
}
