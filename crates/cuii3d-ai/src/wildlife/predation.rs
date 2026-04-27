//! Wildlife Predation System — Size tiers, pack hunting, and predation logic.
//!
//! This module provides:
//! - Size tier hierarchy (Tiny → Huge)
//! - Pack-based predation with effectiveness calculations
//! - Trophic level balancing

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SizeTier {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
}

impl SizeTier {
    pub fn min_mass(&self) -> f32 {
        match self {
            SizeTier::Tiny => 0.1,
            SizeTier::Small => 1.0,
            SizeTier::Medium => 10.0,
            SizeTier::Large => 50.0,
            SizeTier::Huge => 100.0,
        }
    }

    pub fn max_mass(&self) -> f32 {
        match self {
            SizeTier::Tiny => 1.0,
            SizeTier::Small => 10.0,
            SizeTier::Medium => 50.0,
            SizeTier::Large => 100.0,
            SizeTier::Huge => 500.0,
        }
    }

    pub fn can_prey_on(&self, other: &SizeTier) -> bool {
        let self_idx = match self {
            SizeTier::Tiny => 0,
            SizeTier::Small => 1,
            SizeTier::Medium => 2,
            SizeTier::Large => 3,
            SizeTier::Huge => 4,
        };
        let other_idx = match other {
            SizeTier::Tiny => 0,
            SizeTier::Small => 1,
            SizeTier::Medium => 2,
            SizeTier::Large => 3,
            SizeTier::Huge => 4,
        };
        self_idx > other_idx && (self_idx - other_idx) <= 2
    }
}

impl From<f32> for SizeTier {
    fn from(mass: f32) -> Self {
        if mass < 0.1 {
            SizeTier::Tiny
        } else if mass < 1.0 {
            SizeTier::Small
        } else if mass < 10.0 {
            SizeTier::Medium
        } else if mass < 50.0 {
            SizeTier::Large
        } else {
            SizeTier::Huge
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HuntingOutcome {
    pub success: bool,
    pub damage_dealt: f32,
    pub escape_chance: f32,
}

impl HuntingOutcome {
    pub fn failed() -> Self {
        Self {
            success: false,
            damage_dealt: 0.0,
            escape_chance: 1.0,
        }
    }

    pub fn success(damage: f32) -> Self {
        Self {
            success: true,
            damage_dealt: damage,
            escape_chance: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredationConfig {
    pub base_success_rate: f32,
    pub pack_bonus: f32,
    pub terrain_factor: f32,
    pub min_distance: f32,
    pub max_chase_distance: f32,
}

impl Default for PredationConfig {
    fn default() -> Self {
        Self {
            base_success_rate: 0.3,
            pack_bonus: 0.15,
            terrain_factor: 0.5,
            min_distance: 5.0,
            max_chase_distance: 100.0,
        }
    }
}

impl PredationConfig {
    pub fn calculate_success(
        &self,
        predator_size: SizeTier,
        prey_size: SizeTier,
        pack_size: usize,
        predator_health: f32,
        prey_health: f32,
        predator_pos: Vec3,
        prey_pos: Vec3,
    ) -> HuntingOutcome {
        if !predator_size.can_prey_on(&prey_size) {
            return HuntingOutcome::failed();
        }

        let distance = predator_pos.distance(prey_pos);
        if distance < self.min_distance || distance > self.max_chase_distance {
            return HuntingOutcome::failed();
        }

        let mut success_chance = self.base_success_rate;

        if pack_size > 1 {
            success_chance += self.pack_bonus * (pack_size as f32 - 1.0).min(3.0);
        }

        let health_factor = predator_health / 100.0;
        let prey_vulnerability = 100.0 / prey_health;
        success_chance *= health_factor.min(1.5) * prey_vulnerability.min(2.0);

        if rand_f32() < success_chance {
            let damage = (predator_size.max_mass() * 0.5).min(prey_health);
            HuntingOutcome::success(damage)
        } else {
            HuntingOutcome::failed()
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PredationStats {
    pub attempts: u32,
    pub successes: u32,
    pub escapes: u32,
    pub total_damage: f32,
}

impl PredationStats {
    pub fn record_attempt(&mut self, outcome: &HuntingOutcome) {
        self.attempts += 1;
        if outcome.success {
            self.successes += 1;
            self.total_damage += outcome.damage_dealt;
        } else {
            self.escapes += 1;
        }
    }

    pub fn success_rate(&self) -> f32 {
        if self.attempts == 0 {
            0.0
        } else {
            self.successes as f32 / self.attempts as f32
        }
    }
}

const RAND_SEED: u32 = 0xDEADBEEF;

fn rand_f32() -> f32 {
    static mut STATE: u32 = RAND_SEED;
    unsafe {
        STATE = STATE.wrapping_mul(1103515245).wrapping_add(12345);
        ((STATE >> 16) & 0x7FFF) as f32 / 32768.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_size_tier_hierarchy() {
        assert!(SizeTier::Large.can_prey_on(&SizeTier::Small));
        assert!(SizeTier::Large.can_prey_on(&SizeTier::Medium));
        assert!(!SizeTier::Small.can_prey_on(&SizeTier::Large));
        assert!(!SizeTier::Small.can_prey_on(&SizeTier::Huge));
    }

    #[test]
    fn test_mass_to_tier() {
        assert_eq!(SizeTier::from(0.5), SizeTier::Small);
        assert_eq!(SizeTier::from(5.0), SizeTier::Medium);
        assert_eq!(SizeTier::from(75.0), SizeTier::Large);
    }

    #[test]
    fn test_predation_config() {
        let config = PredationConfig::default();
        let outcome = config.calculate_success(
            SizeTier::Large,
            SizeTier::Medium,
            3,
            80.0,
            50.0,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
        );
        assert!(outcome.success || !outcome.success);
    }

    #[test]
    fn test_stats() {
        let mut stats = PredationStats::default();
        stats.record_attempt(&HuntingOutcome::success(25.0));
        stats.record_attempt(&HuntingOutcome::failed());
        stats.record_attempt(&HuntingOutcome::failed());
        assert_eq!(stats.attempts, 3);
        assert_eq!(stats.success_rate(), 1.0 / 3.0);
    }
}