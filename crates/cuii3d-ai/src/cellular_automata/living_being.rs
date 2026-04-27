//! LivingBeing ECS component — drives NPC behaviour via CA state.

use super::CellState;
use crate::behavior_tree::context::Target;
use cuii3d_common::Faction;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// ECS component attached to CA-driven NPCs.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LivingBeing {
    pub state: CellState,
    pub faction: Faction,
    pub health: f32,
    pub max_health: f32,
    pub age: u32, // generation counter
    pub energy: f32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub last_ca_tick: u64,
    pub last_known_target: Option<Target>,
}

impl LivingBeing {
    pub fn new(faction: Faction, pos: Vec3) -> Self {
        Self {
            state: CellState::Alive,
            faction,
            health: 100.0,
            max_health: 100.0,
            age: 0,
            energy: 80.0,
            position: pos,
            velocity: Vec3::ZERO,
            last_ca_tick: 0,
            last_known_target: None,
        }
    }

    /// Apply a CA state transition and update derived stats.
    pub fn apply_state(&mut self, new_state: CellState, tick: u64) {
        self.state = new_state;
        self.last_ca_tick = tick;
        self.age += 1;
        self.health = match new_state {
            CellState::Dead => 0.0,
            CellState::Infected => (self.health * 0.92).max(0.0),
            CellState::Swarming => (self.health + 8.0).min(120.0),
            CellState::Dying => (self.health * 0.75).max(0.0),
            _ => self.health,
        };
        self.velocity = match new_state {
            CellState::Swarming => {
                Vec3::new(
                    (self.position.x as i32 % 7) as f32 * 0.8,
                    2.0,
                    (self.position.z as i32 % 7) as f32 * 0.8,
                )
                .normalize_or_zero()
                    * 18.0
            }
            CellState::Cloaked => Vec3::ZERO,
            _ => self.velocity,
        };
    }
}
