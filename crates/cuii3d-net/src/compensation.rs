use glam::{Vec3, Vec4};
use serde::{Deserialize, Serialize};
use crate::utils::{RingBuffer, current_timestamp};

const MAX_HISTORY_FRAMES: usize = 128;
// ...

const MAX_HISTORY_FRAMES: usize = 128;

#[derive(Clone, Debug)]
pub struct LagCompensation {
    max_history: usize,
}

impl LagCompensation {
    pub fn new() -> Self {
        Self {
            max_history: MAX_HISTORY_FRAMES,
        }
    }

    pub fn new_with_history(frames: usize) -> Self {
        Self {
            max_history: frames,
        }
    }

    pub fn max_history(&self) -> usize {
        self.max_history
    }
}

impl Default for LagCompensation {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClientSnapshot {
    pub tick: u32,
    pub timestamp: f64,
    pub position: Vec3,
    pub rotation: Vec4,
    pub velocity: Vec3,
    pub client_time: f64,
}

impl ClientSnapshot {
    pub fn new(
        tick: u32,
        position: Vec3,
        rotation: Vec4,
        velocity: Vec3,
        client_time: f64,
    ) -> Self {
        Self {
            tick,
            timestamp: current_timestamp(),
            position,
            rotation,
            velocity,
            client_time,
        }
    }

    pub fn lerp_to(&self, other: &ClientSnapshot, t: f32) -> ClientSnapshot {
        let lerp_q = |a: Vec4, b: Vec4, t: f32| -> Vec4 {
            let dot = a.dot(b);
            let sign = if dot < 0.0 { -1.0 } else { 1.0 };
            Vec4::new(
                a.x + (b.x * sign - a.x) * t,
                a.y + (b.y * sign - a.y) * t,
                a.z + (b.z * sign - a.z) * t,
                a.w + (b.w * sign - a.w) * t,
            )
        };

        ClientSnapshot {
            tick: other.tick,
            timestamp: other.timestamp,
            position: self.position.lerp(other.position, t),
            rotation: lerp_q(self.rotation, other.rotation, t),
            velocity: self.velocity.lerp(other.velocity, t),
            client_time: other.client_time,
        }
    }
}

pub struct SnapshotHistory {
    history: RingBuffer<ClientSnapshot>,
    max_size: usize,
}

impl SnapshotHistory {
    pub fn new(max_size: usize) -> Self {
        Self {
            history: RingBuffer::new(max_size),
            max_size,
        }
    }

    pub fn push(&mut self, snapshot: ClientSnapshot) {
        self.history.push(snapshot);
    }

    pub fn get_for_tick(&self, tick: u32) -> Option<&ClientSnapshot> {
        self.history.iter().find(|s| s.tick == tick)
    }

    pub fn get_latest(&self) -> Option<&ClientSnapshot> {
        self.history.back()
    }

    pub fn get_closest_before(&self, client_time: f64) -> Option<&ClientSnapshot> {
        self.history
            .iter()
            .filter(|s| s.client_time <= client_time)
            .max_by(|a, b| a.client_time.partial_cmp(&b.client_time).unwrap())
    }

    pub fn get_closest_after(&self, client_time: f64) -> Option<&ClientSnapshot> {
        self.history
            .iter()
            .filter(|s| s.client_time >= client_time)
            .min_by(|a, b| a.client_time.partial_cmp(&b.client_time).unwrap())
    }

    pub fn interpolate_at(&self, server_time: f64) -> Option<ClientSnapshot> {
        let before = self.get_closest_before(server_time)?;
        let after = self.get_closest_after(server_time)?;

        if before.tick == after.tick {
            return Some(before.clone());
        }

        let t = ((server_time - before.client_time) / (after.client_time - before.client_time))
            .clamp(0.0, 1.0);
        Some(before.lerp_to(after, t as f32))
    }

    pub fn len(&self) -> usize {
        self.history.len()
    }
    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HitEvent {
    pub hit_entity: u32,
    pub shooter_entity: u32,
    pub hit_position: Vec3,
    pub server_tick: u32,
    pub client_tick_at_fire: u32,
    pub server_time: f64,
}

impl HitEvent {
    pub fn new(
        hit_entity: u32,
        shooter_entity: u32,
        hit_position: Vec3,
        server_tick: u32,
        client_tick_at_fire: u32,
    ) -> Self {
        Self {
            hit_entity,
            shooter_entity,
            hit_position,
            server_tick,
            client_tick_at_fire,
            server_time: current_timestamp(),
        }
    }

    pub fn is_valid(&self, hitbox_history: &SnapshotHistory) -> bool {
        if let Some(snapshot) = hitbox_history.get_for_tick(self.server_tick) {
            let distance = snapshot.position.distance(self.hit_position);
            return distance < 2.0;
        }

        if let Some(interpolated) = hitbox_history.interpolate_at(self.server_time) {
            let distance = interpolated.position.distance(self.hit_position);
            return distance < 2.0;
        }

        false
    }
}

pub struct HitRegistration {
    pending_hits: Vec<HitEvent>,
    confirmed_hits: Vec<HitEvent>,
    rejected_hits: Vec<HitEvent>,
}

impl HitRegistration {
    pub fn new() -> Self {
        Self {
            pending_hits: Vec::new(),
            confirmed_hits: Vec::new(),
            rejected_hits: Vec::new(),
        }
    }

    pub fn register_hit(&mut self, hit: HitEvent) {
        self.pending_hits.push(hit);
    }

    pub fn confirm_hit(&mut self, hit_index: usize) {
        if hit_index < self.pending_hits.len() {
            let hit = self.pending_hits.remove(hit_index);
            self.confirmed_hits.push(hit);
        }
    }

    pub fn reject_hit(&mut self, hit_index: usize) {
        if hit_index < self.pending_hits.len() {
            let hit = self.pending_hits.remove(hit_index);
            self.rejected_hits.push(hit);
        }
    }

    pub fn validate_pending(&mut self, hitbox_history: &SnapshotHistory) {
        let mut i = 0;
        while i < self.pending_hits.len() {
            if self.pending_hits[i].is_valid(hitbox_history) {
                self.confirmed_hits.push(self.pending_hits.remove(i));
            } else {
                i += 1;
            }
        }
    }

    pub fn get_confirmed(&self) -> &[HitEvent] {
        &self.confirmed_hits
    }
    pub fn get_rejected(&self) -> &[HitEvent] {
        &self.rejected_hits
    }
    pub fn get_pending_count(&self) -> usize {
        self.pending_hits.len()
    }
}

impl Default for HitRegistration {
    fn default() -> Self {
        Self::new()
    }
}

pub fn estimate_server_time(client_time: f64, rtt_ms: f64) -> f64 {
    client_time + (rtt_ms / 1000.0) / 2.0
}

pub fn calculate_interpolation_delay(rtt_ms: f64) -> f32 {
    (rtt_ms / 1000.0 * 2.0).clamp(0.05, 0.2) as f32
}
