//! Reward calculation for Lattice AI.

use cuii3d_common::lattice_types::{LatticeRewardConfig, LatticeRewardEvent};

#[cfg(test)]
mod tests {
    use super::*;
    use cuii3d_common::lattice_types::{LatticeRewardConfig, LatticeRewardEvent};

    #[test]
    fn test_physics_reward() {
        let config = LatticeRewardConfig {
            biomass_consumed: 1.0,
            crystal_grown: 10.0,
            thermal_stable: 5.0,
            player_harvested: 100.0,
            territory_expanded: 2.0,
            fire_escaped: 50.0,
            player_aggro_caused: -1.0,
            fire_damaged: -5.0,
            freezing_damage: -2.0,
            overheating_damage: -2.0,
            starvation: -1.0,
            thermal_danger: -1.0,
            player_killed: 200.0,
            territory_lost: -2.0,
        };

        assert_eq!(config.calculate(&LatticeRewardEvent::CrystalGrown), 10.0);
        assert_eq!(config.calculate(&LatticeRewardEvent::BiomassConsumed(5.0)), 5.0);
    }

    #[test]
    fn test_domain_reward() {
        let config = LatticeRewardConfig {
            biomass_consumed: 1.0,
            crystal_grown: 10.0,
            thermal_stable: 5.0,
            player_harvested: 100.0,
            territory_expanded: 2.0,
            fire_escaped: 50.0,
            player_aggro_caused: -1.0,
            fire_damaged: -5.0,
            freezing_damage: -2.0,
            overheating_damage: -2.0,
            starvation: -1.0,
            thermal_danger: -1.0,
            player_killed: 200.0,
            territory_lost: -2.0,
        };

        assert_eq!(config.calculate(&LatticeRewardEvent::PlayerHarvested), 100.0);
        assert_eq!(config.calculate(&LatticeRewardEvent::PlayerKilled), 200.0);
    }
}
