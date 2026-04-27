//! Simulation logic for Wildlife creatures.
//!
//! This service implements the behavioral updates and environmental interactions
//! for wildlife, coordinating between L1-Common types and L1-Math.

use cuii3d_common::wildlife_types::{EnvironmentalFactors, WildlifeCreatureCore, SpeciesProfile};
use cuii3d_common::wildlife_types::WildlifeSimulationService;
use cuii3d_math::stats;

pub struct WildlifeService;

impl WildlifeSimulationService for WildlifeService {
    fn update(&self, creature: &mut WildlifeCreatureCore, dt: f32, env: &EnvironmentalFactors, _species: &SpeciesProfile) {
        let (new_age, new_energy, new_health) = stats::simulate_wildlife_step(creature.age, creature.energy, creature.health, dt);
        creature.age = new_age;
        creature.energy = new_energy;
        creature.health = new_health;

        creature.needs[0] = stats::calculate_energy_need(creature.energy);
        creature.needs[1] = 50.0;
        creature.needs[2] = if self.predator_nearby(env, creature.position) { 100.0 } else { 0.0 };
        creature.needs[3] = if creature.energy < 20.0 { 80.0 } else { 0.0 };

        if creature.energy < 0.0 {
            creature.health = stats::update_health_decay(creature.health, dt, 10.0);
        }
        if creature.health <= 0.0 {
            creature.state = cuii3d_common::wildlife_types::CreatureAIState::Dead;
        }
    }

    fn predator_nearby(&self, _env: &EnvironmentalFactors, _pos: [f32; 3]) -> bool {
        false
    }

    fn food_availability(&self, env: &EnvironmentalFactors, _species_id: &cuii3d_common::wildlife_types::SpeciesId) -> f32 {
        match env.season {
            cuii3d_common::wildlife_types::Season::Spring => 0.9,
            cuii3d_common::wildlife_types::Season::Summer => 1.0,
            cuii3d_common::wildlife_types::Season::Autumn => 0.6,
            cuii3d_common::wildlife_types::Season::Winter => 0.2,
        }
    }

    fn apply_damage(&self, creature: &mut WildlifeCreatureCore, amount: f32) {
        creature.health = stats::apply_wildlife_delta(creature.health, -amount, creature.max_health);
        if creature.health <= 0.0 {
            creature.state = cuii3d_common::wildlife_types::CreatureAIState::Dead;
        }
    }

    fn apply_heal(&self, creature: &mut WildlifeCreatureCore, amount: f32) {
        creature.health = stats::apply_wildlife_delta(creature.health, amount, creature.max_health);
    }

    fn apply_eat(&self, creature: &mut WildlifeCreatureCore, amount: f32) {
        creature.energy = stats::apply_wildlife_delta(creature.energy, amount, 100.0);
    }
}
