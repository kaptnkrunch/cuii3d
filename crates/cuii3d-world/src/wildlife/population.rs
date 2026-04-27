//! Wildlife Population — Population management and territory.
use cuii3d_common::wildlife_types::{WildlifeCreatureCore, EnvironmentalFactors, SizeTier, SpeciesId, CreatureAIState};

use cuii3d_common::wildlife_types::WildlifeSimulationService;
use cuii3d_common::SpeciesDatabase;
use glam::Vec3;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct WildlifePopulation {
    pub species_id: SpeciesId,
    pub current_count: u32,
    pub max_capacity: u32,
    pub min_viable: u32,
    pub spawn_cooldown: f32,
    pub spawn_timer: f32,
    pub territory_claims: Vec<Territory>,
    pub population_history: Vec<u32>,
    pub size_tier: SizeTier,
    pub pack_size: u32,
    pub pack_leader: Option<u64>,
}

impl WildlifePopulation {
    pub fn new(species_id: SpeciesId, max_capacity: u32) -> Self {
        let size_tier = match max_capacity {
            0..=5 => SizeTier::Tiny,
            6..=20 => SizeTier::Small,
            21..=100 => SizeTier::Medium,
            101..=500 => SizeTier::Large,
            _ => SizeTier::Huge,
        };

        let pack_size = match size_tier {
            SizeTier::Tiny | SizeTier::Micro => 1,
            SizeTier::Small => 3,
            SizeTier::Medium => 5,
            SizeTier::Large => 6,
            SizeTier::Colossal | SizeTier::Huge => 9,
        };

        Self {
            species_id,
            current_count: 0,
            max_capacity,
            min_viable: 3,
            spawn_cooldown: 30.0,
            spawn_timer: 0.0,
            territory_claims: Vec::new(),
            population_history: Vec::new(),
            size_tier,
            pack_size,
            pack_leader: None,
        }
    }

    pub fn update(&mut self, dt: f32, food_available: f32, predator_pressure: f32) {
        self.spawn_timer += dt;

        let growth_rate = self.calculate_growth_rate(food_available, predator_pressure);

        if self.spawn_timer >= self.spawn_cooldown && self.current_count < self.max_capacity {
            if growth_rate > 0.0 && self.current_count >= self.min_viable {
                let births = ((self.current_count as f32) * growth_rate * dt).ceil() as u32;
                self.current_count = (self.current_count + births).min(self.max_capacity);
                self.spawn_timer = 0.0;
            }
        }

        let death_rate = self.calculate_death_rate(predator_pressure, food_available);
        let mut deaths = ((self.current_count as f32) * death_rate * dt).ceil() as u32;

        // Pack predation: larger packs are more effective hunters but also more vulnerable
        let pack_effectiveness = 1.0 + (self.pack_size as f32 - 1.0) * 0.15;
        let pack_vulnerability = 1.0 + (self.pack_size as f32 - 1.0) * 0.05;

        deaths = (deaths as f32 * pack_effectiveness / pack_vulnerability) as u32;
        self.current_count = self.current_count.saturating_sub(deaths);

        self.population_history.push(self.current_count);
        if self.population_history.len() > 100 {
            self.population_history.remove(0);
        }
    }

    fn calculate_growth_rate(&self, food: f32, predator_pressure: f32) -> f32 {
        let capacity_factor = 1.0 - (self.current_count as f32 / self.max_capacity as f32);
        let food_factor = food.clamp(0.0, 1.0);
        let predator_factor = 1.0 - predator_pressure.clamp(0.0, 1.0);

        let base_rate = 0.1;
        base_rate * capacity_factor * food_factor * predator_factor
    }

    fn calculate_death_rate(&self, predator_pressure: f32, food: f32) -> f32 {
        let starvation = if food < 0.2 { 0.1 } else { 0.0 };
        let predation = predator_pressure * 0.2;
        let base = 0.01;

        base + starvation + predation
    }

    pub fn is_viable(&self) -> bool {
        self.current_count >= self.min_viable
    }

    pub fn population_pressure(&self) -> f32 {
        self.current_count as f32 / self.max_capacity as f32
    }

    pub fn add_creature(&mut self) {
        if self.current_count < self.max_capacity {
            self.current_count += 1;
        }
    }

    pub fn remove_creature(&mut self) {
        if self.current_count > 0 {
            self.current_count -= 1;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Territory {
    pub center: Vec3,
    pub radius: f32,
    pub owner_id: Option<u64>,
    pub claimed: bool,
}

impl Territory {
    pub fn new(center: Vec3, radius: f32) -> Self {
        Self {
            center,
            radius,
            owner_id: None,
            claimed: false,
        }
    }

    pub fn contains(&self, point: Vec3) -> bool {
        self.center.distance(point) <= self.radius
    }

    pub fn claim(&mut self, owner_id: u64) {
        self.owner_id = Some(owner_id);
        self.claimed = true;
    }

    pub fn release(&mut self) {
        self.owner_id = None;
        self.claimed = false;
    }

    pub fn overlap(&self, other: &Territory) -> bool {
        self.center.distance(other.center) < (self.radius + other.radius)
    }
}

pub struct WildlifeManager {
    populations: HashMap<SpeciesId, WildlifePopulation>,
    pub species_db: SpeciesDatabase,
    pub active_creatures: Vec<WildlifeCreatureCore>,
    food_web: FoodWeb,
    simulation_active: bool,
    time: f32,
}

impl WildlifeManager {
    pub fn new() -> Self {
        Self {
            populations: HashMap::new(),
            species_db: SpeciesDatabase::new(),
            active_creatures: Vec::new(),
            food_web: FoodWeb::new(),
            simulation_active: true,
            time: 0.0,
        }
    }

    pub fn register_species(&mut self, species_id: SpeciesId, max_capacity: u32) {
        self.populations.insert(
            species_id,
            WildlifePopulation::new(species_id, max_capacity),
        );
    }

    pub fn update(&mut self, dt: f32, environmental_factors: &EnvironmentalFactors, service: &impl WildlifeSimulationService) {
        if !self.simulation_active {
            return;
        }

        self.time += dt;

        let species_ids: Vec<SpeciesId> = self.populations.keys().cloned().collect();
        for id in species_ids {
            let predator = self.calculate_predator_pressure(id);
            if let Some(population) = self.populations.get_mut(&id) {
                let food = service.food_availability(environmental_factors, &population.species_id);
                population.update(dt, food, predator);
            }
        }

        // Update creatures using indices to avoid borrow conflicts
        let mut i = 0;
        while i < self.active_creatures.len() {
            let species_id = self.active_creatures[i].species_id;
            if let Some(species) = self.species_db.species.get(species_id.0 as usize) {
                service.update(&mut self.active_creatures[i], dt, environmental_factors, species);
            }
            i += 1;
        }

        self.cleanup_dead_creatures();
    }

    fn calculate_predator_pressure(&self, species_id: SpeciesId) -> f32 {
        let mut pressure = 0.0;

        for (predator_id, preys) in &self.food_web.relationships {
            if preys.contains(&species_id) {
                if let Some(pop) = self.populations.get(predator_id) {
                    pressure += pop.population_pressure();
                }
            }
        }

        pressure.min(1.0)
    }

    fn cleanup_dead_creatures(&mut self) {
        self.active_creatures.retain(|c| c.health > 0.0);
    }

    pub fn spawn_creature(&mut self, species_id: SpeciesId, position: Vec3) -> Option<u64> {
        let population = self.populations.get_mut(&species_id)?;

        if population.current_count >= population.max_capacity {
            return None;
        }

        let creature_id = rand_u64();
        let creature = WildlifeCreatureCore {
            id: creature_id,
            species_id,
            health: 100.0,
            max_health: 100.0,
            hunger: 50.0,
            thirst: 50.0,
            energy: 100.0,
            age: 0.0,
            position: position.into(),
            velocity: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            needs: [0.0; 7],
            target: None,
            state: CreatureAIState::Idle,
            locomotion: cuii3d_common::types::LocomotionState::default(),
        };

        population.add_creature();
        self.active_creatures.push(creature);

        Some(creature_id)
    }

    pub fn get_population(&self, species_id: SpeciesId) -> Option<&WildlifePopulation> {
        self.populations.get(&species_id)
    }

    pub fn get_creature(&self, id: u64) -> Option<&WildlifeCreatureCore> {
        self.active_creatures.iter().find(|c| c.id == id)
    }

    pub fn creature_count(&self) -> usize {
        self.active_creatures.len()
    }
}

impl Default for WildlifeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Shared contract between L2 and L3 — defined in L1.
pub struct FoodWeb {
    pub relationships: HashMap<SpeciesId, HashSet<SpeciesId>>,
}

impl FoodWeb {
    pub fn new() -> Self {
        let mut relationships = HashMap::new();

        relationships.insert(SpeciesId(1), HashSet::new());
        relationships.insert(SpeciesId(2), HashSet::new());
        relationships.insert(SpeciesId(3), [SpeciesId(1), SpeciesId(2)].into_iter().collect());
        relationships.insert(SpeciesId(4), [SpeciesId(1), SpeciesId(2), SpeciesId(3)].into_iter().collect());

        Self { relationships }
    }

    pub fn add_predator_prey(&mut self, predator: SpeciesId, prey: SpeciesId) {
        self.relationships.entry(predator).or_default().insert(prey);
    }

    pub fn get_prey(&self, predator: SpeciesId) -> Vec<SpeciesId> {
        self.relationships.get(&predator).map(|s| s.iter().copied().collect()).unwrap_or_default()
    }

    pub fn can_hunt(&self, predator: SpeciesId, prey: SpeciesId) -> bool {
        self.relationships.get(&predator).map(|s| s.contains(&prey)).unwrap_or(false)
    }
}

impl Default for FoodWeb {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(5555555);
}

pub fn rand_u64() -> u64 {
    RNG.with(|s| {
        let state = unsafe { &mut *s.get() };
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    })
}