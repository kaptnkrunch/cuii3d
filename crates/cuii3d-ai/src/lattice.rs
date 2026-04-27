//! Core state definitions for the Lattice AI.
//!
//! This module defines the needs and environment of the alien crystalline entity,
//! ensuring a shared state between the client AI and physics telemetry.
//!
//! These types are defined in `cuii3d-common` to allow sharing between
//! physics (L2) and AI (L2) without circular dependencies.
//!
//! Rust guideline compliant 2026-02-21

pub use cuii3d_common::lattice_types::{
    LatticeAction, LatticeEnvironment, LatticeNeeds, LatticeResult, LatticeRewardConfig,
    LatticeRewardEvent,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lattice_needs_default() {
        let needs = LatticeNeeds::default();
        assert_eq!(needs.biomass, 50.0);
        assert_eq!(needs.structural, 100.0);
    }

    #[test]
    fn test_lattice_env_default() {
        let env = LatticeEnvironment::default();
        assert_eq!(env.temperature, 20.0);
        assert_eq!(env.player_distance, f32::MAX);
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
