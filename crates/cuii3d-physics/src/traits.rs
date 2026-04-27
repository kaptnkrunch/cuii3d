//! Physics and Lattice simulation traits.

use cuii3d_common::lattice_types::{LatticeNeeds, LatticeEnvironment, LatticeRewardConfig, LatticeRewardEvent};

/// Trait for systems that can be stepped forward in time.
pub trait Stepper: Send + Sync {
    fn step(&mut self, dt: f32);
}

pub trait LatticeSimulationService: Send + Sync {
    fn update_thermal_response(&self, needs: &mut LatticeNeeds, env: &LatticeEnvironment);
    fn update_aggression(&self, needs: &mut LatticeNeeds, env: &LatticeEnvironment);
    fn calculate_reward(&self, config: &LatticeRewardConfig, event: &LatticeRewardEvent) -> f32;
}
