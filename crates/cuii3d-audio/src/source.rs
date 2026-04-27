// Rust guideline compliant 2026-02-21

//! Audio source definitions with spatial positioning

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LoopMode {
    #[default]
    Once,
    Loop,
    PingPong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSource {
    pub id: String,
    pub position: Vec3,
    pub volume: f32,
    pub pitch: f32,
    pub radius: f32,
    pub min_distance: f32,
    pub active: bool,
    pub loop_mode: LoopMode,
}

impl AudioSource {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            position: Vec3::ZERO,
            volume: 1.0,
            pitch: 1.0,
            radius: 100.0,
            min_distance: 1.0,
            active: true,
            loop_mode: LoopMode::Once,
        }
    }

    pub fn with_position(mut self, pos: Vec3) -> Self {
        self.position = pos;
        self
    }

    pub fn with_volume(mut self, v: f32) -> Self {
        self.volume = v.clamp(0.0, 1.0);
        self
    }

    pub fn with_pitch(mut self, p: f32) -> Self {
        self.pitch = p.max(0.1);
        self
    }

    pub fn with_radius(mut self, r: f32) -> Self {
        self.radius = r.max(0.1);
        self
    }

    pub fn with_min_distance(mut self, d: f32) -> Self {
        self.min_distance = d.max(0.01);
        self
    }

    pub fn with_loop(mut self, mode: LoopMode) -> Self {
        self.loop_mode = mode;
        self
    }

    pub fn gain_at(&self, listener_pos: Vec3) -> f32 {
        let dist = self.position.distance(listener_pos);
        if dist >= self.radius {
            return 0.0;
        }
        let d = dist.max(self.min_distance);
        let linear = self.min_distance / d;
        let rolloff = {
            let t = 1.0 - (dist / self.radius);
            t * t
        };
        (linear * rolloff * self.volume).clamp(0.0, 1.0)
    }

    pub fn pan_at(&self, listener_pos: Vec3, listener_right: Vec3) -> f32 {
        let dir = (self.position - listener_pos).normalize_or_zero();
        dir.dot(listener_right).clamp(-1.0, 1.0)
    }
}