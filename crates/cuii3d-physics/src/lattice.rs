//! Simulation logic for the Lattice AI.
//!
//! This service implements the state updates and reward calculations for the
//! crystalline entity, coordinating between L1-Common types and L1-Math.

use crate::traits::LatticeSimulationService;
use cuii3d_common::lattice_types::{LatticeEnvironment, LatticeNeeds, LatticeRewardConfig, LatticeRewardEvent};
use cuii3d_math::lattice;

/// Service providing simulation updates for Lattice entities.
pub struct LatticeService;

impl LatticeSimulationService for LatticeService {
    fn update_thermal_response(&self, needs: &mut LatticeNeeds, env: &LatticeEnvironment) {
        let mut delta = 0.0;
        if env.temperature < 0.0 || env.temperature > 60.0 {
            delta = -10.0;
        } else if env.temperature < 10.0 || env.temperature > 40.0 {
            delta = -2.0;
        } else if env.temperature >= 20.0 && env.temperature <= 30.0 {
            delta = 1.0;
        }
        needs.structural = lattice::update_structural_needs(needs.structural, delta);
    }

    fn update_aggression(&self, needs: &mut LatticeNeeds, env: &LatticeEnvironment) {
        let target_aggression = if needs.structural < 30.0 || needs.energy < 20.0 {
            80.0
        } else if env.neighbor_aggression > 50.0 {
            60.0
        } else {
            10.0
        };
        needs.replication += lattice::calculate_replication_increment(target_aggression, needs.replication);
    }

fn calculate_reward(&self, config: &LatticeRewardConfig, event: &LatticeRewardEvent) -> f32 {
        config.calculate(event)
    }
}
