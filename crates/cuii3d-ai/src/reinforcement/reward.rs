//! Reward configuration for NPC reinforcement learning.

use serde::{Deserialize, Serialize};
use cuii3d_common::{LatticeRewardConfig, LatticeRewardEvent};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NPRewardConfig {
    pub kill: f32,
    pub assist: f32,
    pub damage_dealt: f32,
    pub death: f32,
    pub damage_taken: f32,
    pub survival_time: f32,
    pub objective_capture: f32,
    pub objective_loss: f32,
    pub ammo_empty: f32,
    pub health_pack: f32,
    pub grenade_hit: f32,
    pub headshot: f32,
    pub multikill: f32,
    pub cover_used: f32,
    pub flanking: f32,
    pub outnumbered: f32,
    pub goal_reward_scale: f32,
    pub goal_penalty_scale: f32,
}

impl Default for NPRewardConfig {
    fn default() -> Self {
        Self {
            kill: 100.0,
            assist: 50.0,
            damage_dealt: 1.0,
            death: -50.0,
            damage_taken: -0.5,
            survival_time: 0.1,
            objective_capture: 75.0,
            objective_loss: -30.0,
            ammo_empty: -5.0,
            health_pack: 25.0,
            grenade_hit: 40.0,
            headshot: 25.0,
            multikill: 50.0,
            cover_used: 10.0,
            flanking: 15.0,
            outnumbered: -10.0,
            goal_reward_scale: 1.0,
            goal_penalty_scale: 1.0,
        }
    }
}

impl NPRewardConfig {
    pub fn aggressive() -> Self {
        Self {
            kill: 150.0,
            damage_dealt: 2.0,
            flanking: 30.0,
            ..Default::default()
        }
    }

    pub fn defensive() -> Self {
        Self {
            kill: 80.0,
            damage_dealt: 0.5,
            damage_taken: -1.0,
            cover_used: 20.0,
            survival_time: 0.2,
            ..Default::default()
        }
    }

    pub fn balanced() -> Self {
        Self::default()
    }

    pub fn calculate_reward(&self, event: &RewardEvent) -> f32 {
        match event {
            RewardEvent::Kill => self.kill,
            RewardEvent::Assist => self.assist,
            RewardEvent::DamageDealt(amount) => self.damage_dealt * amount,
            RewardEvent::Death => self.death,
            RewardEvent::DamageTaken(amount) => self.damage_taken * amount,
            RewardEvent::SurvivalTick => self.survival_time,
            RewardEvent::ObjectiveCapture => self.objective_capture,
            RewardEvent::ObjectiveLoss => self.objective_loss,
            RewardEvent::AmmoEmpty => self.ammo_empty,
            RewardEvent::HealthPack => self.health_pack,
            RewardEvent::GrenadeHit => self.grenade_hit,
            RewardEvent::Headshot => self.headshot,
            RewardEvent::Multikill(count) => self.multikill * (*count as f32),
            RewardEvent::CoverUsed => self.cover_used,
            RewardEvent::Flanking => self.flanking,
            RewardEvent::Outnumbered => self.outnumbered,
            RewardEvent::Custom(value) => *value,
        }
    }
}

#[derive(Debug, Clone)]
pub enum RewardEvent {
    Kill,
    Assist,
    DamageDealt(f32),
    Death,
    DamageTaken(f32),
    SurvivalTick,
    ObjectiveCapture,
    ObjectiveLoss,
    AmmoEmpty,
    HealthPack,
    GrenadeHit,
    Headshot,
    Multikill(u32),
    CoverUsed,
    Flanking,
    Outnumbered,
    Custom(f32),
}

pub struct RewardAccumulator {
    total: f32,
    events: Vec<(RewardEvent, f32)>,
}

impl RewardAccumulator {
    pub fn new() -> Self {
        Self {
            total: 0.0,
            events: Vec::new(),
        }
    }

    pub fn add(&mut self, event: RewardEvent, config: &NPRewardConfig) {
        let reward = config.calculate_reward(&event);
        self.total += reward;
        self.events.push((event, reward));
    }

    pub fn total(&self) -> f32 {
        self.total
    }

    pub fn events(&self) -> &[(RewardEvent, f32)] {
        &self.events
    }

    pub fn reset(&mut self) {
        self.total = 0.0;
        self.events.clear();
    }

    pub fn summary(&self) -> RewardSummary {
        let mut kill_reward = 0.0;
        let mut damage_reward = 0.0;
        let mut death_penalty = 0.0;
        let mut survival_reward = 0.0;
        let mut other = 0.0;

        for (event, reward) in &self.events {
            match event {
                RewardEvent::Kill | RewardEvent::Headshot | RewardEvent::Multikill(_) => {
                    kill_reward += reward
                }
                RewardEvent::DamageDealt(_) | RewardEvent::GrenadeHit => damage_reward += reward,
                RewardEvent::Death | RewardEvent::DamageTaken(_) | RewardEvent::Outnumbered => {
                    death_penalty += reward
                }
                RewardEvent::SurvivalTick => survival_reward += reward,
                _ => other += reward,
            }
        }

        RewardSummary {
            total: self.total,
            kill_reward,
            damage_reward,
            death_penalty,
            survival_reward,
            other,
        }
    }
}

impl Default for RewardAccumulator {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct RewardSummary {
    pub total: f32,
    pub kill_reward: f32,
    pub damage_reward: f32,
    pub death_penalty: f32,
    pub survival_reward: f32,
    pub other: f32,
}

// (All LatticeRewardEvent and LatticeRewardConfig removed, now using cuii3d_common)


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = NPRewardConfig::default();
        assert_eq!(config.kill, 100.0);
        assert_eq!(config.death, -50.0);
    }

    #[test]
    fn test_aggressive_config() {
        let config = NPRewardConfig::aggressive();
        assert!(config.kill > 100.0);
        assert!(config.damage_dealt > 1.0);
    }

    #[test]
    fn test_reward_calculation() {
        let config = NPRewardConfig::default();
        assert_eq!(config.calculate_reward(&RewardEvent::Kill), 100.0);
        assert_eq!(
            config.calculate_reward(&RewardEvent::DamageDealt(50.0)),
            50.0
        );
    }

    #[test]
    fn test_accumulator() {
        let config = NPRewardConfig::default();
        let mut accumulator = RewardAccumulator::new();

        accumulator.add(RewardEvent::Kill, &config);
        accumulator.add(RewardEvent::DamageDealt(100.0), &config);
        accumulator.add(RewardEvent::Death, &config);

        assert_eq!(accumulator.total(), 150.0);
    }

    #[test]
    fn test_lattice_reward_calculation() {
        let config = LatticeRewardConfig::default();
        assert_eq!(config.calculate(&LatticeRewardEvent::CrystalGrown), 25.0);
        assert_eq!(
            config.calculate(&LatticeRewardEvent::BiomassConsumed(10.0)),
            5.0
        );
        assert_eq!(
            config.calculate(&LatticeRewardEvent::FireDamaged(2.0)),
            -40.0
        );
    }

    #[test]
    fn test_lattice_aggressive_config() {
        let config = LatticeRewardConfig::aggressive();
        assert_eq!(config.player_harvested, 150.0);
        assert_eq!(config.fire_damaged, -10.0);
    }
}

// Rust guideline compliant 2026-02-21
