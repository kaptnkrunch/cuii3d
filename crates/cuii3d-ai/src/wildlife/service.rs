//! Simulation logic for Wildlife creatures.
//!
//! This service implements the behavioral updates and environmental interactions
//! for wildlife, coordinating between L1-Common types and L1-Math.

use cuii3d_common::wildlife_types::{EnvironmentalFactors, WildlifeCreatureCore, WildlifeSpecies, WildlifeManagementService};
use cuii3d_common::wildlife_types::WildlifeSimulationService;
use cuii3d_math::stats;

pub struct WildlifeService;

impl WildlifeManagementService for WildlifeService {
    fn register_species(&self, db: &mut cuii3d_common::wildlife_types::SpeciesDatabase, species: cuii3d_common::wildlife_types::WildlifeSpecies) -> u32 {
        let id = db.next_id;
        db.next_id += 1;
        let mut species = species;
        species.id = id;
        db.species_by_name.insert(species.name.clone(), id);
        db.species.insert(id as usize, species);
        id as u32
    }

    fn get_species<'a>(&self, db: &'a cuii3d_common::wildlife_types::SpeciesDatabase, id: u32) -> Option<&'a cuii3d_common::wildlife_types::WildlifeSpecies> {
        db.species.get(id as usize)
    }

    fn add_predator_prey(&self, web: &mut cuii3d_common::wildlife_types::FoodWeb, predator: u32, prey: u32) {
        web.relationships.entry(predator).or_default().insert(prey);
    }

    fn can_hunt_species(&self, web: &cuii3d_common::wildlife_types::FoodWeb, predator: u32, prey: u32) -> bool {
        web.relationships.get(&predator).map(|s| s.contains(&prey)).unwrap_or(false)
    }
}

impl WildlifeSimulationService for WildlifeService {
    fn update(&self, creature: &mut WildlifeCreatureCore, dt: f32, env: &EnvironmentalFactors, _species: &WildlifeSpecies) {
        let (new_age, new_energy, new_health) = stats::simulate_wildlife_step(creature.age, creature.energy, creature.health, dt);
        creature.age = new_age;
        creature.energy = new_energy;
        creature.health = new_health;

        creature.needs[0] = stats::calculate_energy_need(creature.energy);
        creature.needs[1] = 50.0;
        creature.needs[2] = if self.predator_nearby(env, creature.position.into()) { 100.0 } else { 0.0 };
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

    fn food_availability(&self, env: &EnvironmentalFactors, _species_id: &u32) -> f32 {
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
