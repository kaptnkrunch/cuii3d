//! POD wildlife types for L0 Core.
use crate::vitality_types::VitalityComponent;
use crate::types::LocomotionState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelType {
    Standard,
    Detailed,
    LowPoly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SizeCategory {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityPattern {
    Diurnal,
    Nocturnal,
    Crepuscular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimalCategory {
    Herbivore,
    Carnivore,
    Omnivore,
    Decomposer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrophicLevel {
    Producer,
    PrimaryConsumer,
    Herbivore,
    SecondaryConsumer,
    TertiaryConsumer,
    ApexPredator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SizeTier {
    Tiny,
    Micro,
    Small,
    Medium,
    Large,
    Colossal,
    Huge,
}

pub type SpeciesId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatureAIState {
    Idle,
    Wandering,
    Hunting,
    Fleeing,
    Sleeping,
    Socializing,
    Eating,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WildlifeCreatureCore {
    pub id: u64,
    pub species_id: SpeciesId,
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub energy: f32,
    pub age: f32,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub rotation: [f32; 4],
    pub needs: [f32; 7],
    pub target: Option<[f32; 3]>,
    pub state: CreatureAIState,
    pub locomotion: LocomotionState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentalFactors {
    pub temperature: f32,
    pub humidity: f32,
    pub light_level: f32,
    pub wind_vector: [f32; 3],
    pub precipitation: f32,
    pub time_of_day: f32,
    pub season: Season,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WildlifeSpecies {
    pub id: SpeciesId,
    pub name_hash: u64,
    pub category: AnimalCategory,
    pub trophic_level: TrophicLevel,
    pub model_type: ModelType,
    pub size_category: SizeCategory,
    pub speed: f32,
    pub health: f32,
    pub damage: f32,
    pub detection_range: f32,
    pub fear_radius: f32,
    pub name: String,
    pub biome_requirements: BiomeRequirements,
    pub behavior: BehaviorProfile,
    pub genetics: GeneticTemplate,
}

#[derive(Debug, Clone, Default)]
pub struct SpeciesDatabase {
    pub species: Vec<WildlifeSpecies>,
    pub species_by_name: std::collections::HashMap<String, SpeciesId>,
    pub next_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BiomeRequirements {
    pub min_temp: f32,
    pub max_temp: f32,
    pub min_humidity: f32,
    pub max_humidity: f32,
    pub required_biomes: Vec<u32>,
    pub required_foliage: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorProfile {
    pub aggression: f32,
    pub curiosity: f32,
    pub fear: f32,
    pub sociality: f32,
    pub activity_pattern: ActivityPattern,
    pub flock_herd_size: (u32, u32),
    pub fear_radius: f32,
    pub detection_range: f32,
    pub attack_range: Option<f32>,
    pub territory_size: Option<f32>,
    pub den_requirement: bool,
    pub migration_enabled: bool,
    pub migration_distance: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeneticTemplate {
    pub mutation_rate: f32,
    pub base_vitality: f32,
    pub base_stats: [f32; 8],
    pub variance: f32,
    pub base_health: f32,
    pub base_speed: f32,
    pub base_damage: f32,
    pub size_variance: f32,
    pub color_variations: Vec<String>,
    pub traits: Vec<String>,
}

impl SpeciesDatabase {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct FoodWeb {
    pub relationships: std::collections::HashMap<SpeciesId, std::collections::HashSet<SpeciesId>>,
}

impl FoodWeb {
    pub fn new() -> Self {
        Self::default()
    }
}

pub trait WildlifeSimulationService: Send + Sync {
    fn update(&self, creature: &mut WildlifeCreatureCore, dt: f32, env: &EnvironmentalFactors, species: &WildlifeSpecies);
    fn predator_nearby(&self, env: &EnvironmentalFactors, pos: [f32; 3]) -> bool;
    fn food_availability(&self, env: &EnvironmentalFactors, species_id: &u32) -> f32;
    fn apply_damage(&self, creature: &mut WildlifeCreatureCore, amount: f32);
    fn apply_heal(&self, creature: &mut WildlifeCreatureCore, amount: f32);
    fn apply_eat(&self, creature: &mut WildlifeCreatureCore, amount: f32);
}

pub trait VitalitySimulationService: Send + Sync {
    fn update_vitality(&self, vitality: &mut VitalityComponent, exertion_delta: f32, dt: f32);
    fn update_vitality_with_thermal(&self, vitality: &mut VitalityComponent, thermal: &crate::ThermalComponent, exertion_delta: f32, dt: f32);
    fn calculate_exhaustion_malus(&self, exhaustion: f32) -> f32;
}

pub trait WildlifeManagementService: Send + Sync {
    fn register_species(&self, db: &mut SpeciesDatabase, species: WildlifeSpecies) -> u32;
    fn get_species<'a>(&self, db: &'a SpeciesDatabase, id: u32) -> Option<&'a WildlifeSpecies>;
    fn add_predator_prey(&self, web: &mut FoodWeb, predator: u32, prey: u32);
    fn can_hunt_species(&self, web: &FoodWeb, predator: u32, prey: u32) -> bool;
}
