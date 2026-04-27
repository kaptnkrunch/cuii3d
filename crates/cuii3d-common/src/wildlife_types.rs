//! POD types for Wildlife AI.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpeciesId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnimalCategory {
    Herbivore,
    Carnivore,
    Omnivore,
    Detritivore,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum TrophicLevel {
    Producer,
    PrimaryConsumer,
    SecondaryConsumer,
    TertiaryConsumer,
    ApexPredator,
    Herbivore,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SizeTier {
    Micro,
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Colossal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModelType {
    Biped,
    Quadruped,
    Avian,
    Aquatic,
    Reptilian,
    Standard,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SizeCategory {
    Miniature,
    Compact,
    Standard,
    Large,
    Titanic,
    Small,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActivityPattern {
    Diurnal,
    Nocturnal,
    Crepuscular,
    Cathemeral,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CreatureAIState {
    Idle,
    Wandering,
    Hunting,
    Fleeing,
    Drinking,
    Eating,
    Sleeping,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvironmentalFactors {
    pub temperature: f32,
    pub humidity: f32,
    pub biomass_density: f32,
    pub predator_presence: f32,
    pub light_level: f32,
    pub wind_vector: [f32; 3],
    pub precipitation: f32,
    pub time_of_day: f32,
    pub season: Season,
}

#[derive(Debug, Clone)]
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
    pub locomotion: crate::types::LocomotionState,
}

#[derive(Debug, Clone)]
pub struct SpeciesProfile {
    pub id: SpeciesId,
    pub name: String,
    pub category: AnimalCategory,
    pub trophic_level: TrophicLevel,
    pub base_health: f32,
    pub base_speed: f32,
    pub speed: f32,
    pub health: f32,
    pub damage: f32,
    pub detection_range: f32,
    pub fear_radius: f32,
    pub model_type: ModelType,
    pub size_category: SizeCategory,
    pub activity: ActivityPattern,
    pub biome_reqs: BiomeRequirements,
    pub biome_requirements: BiomeRequirements,
    pub behavior: BehaviorProfile,
    pub genetics: GeneticTemplate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BiomeRequirements {
    pub min_temp: f32,
    pub max_temp: f32,
    pub min_humidity: f32,
    pub max_humidity: f32,
    pub required_biomes: Vec<String>,
    pub required_foliage: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BehaviorProfile {
    pub aggression: f32,
    pub curiosity: f32,
    pub sociality: f32,
    pub fear: f32,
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
    pub dominant_traits: u64,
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

#[derive(Debug, Clone)]
pub struct SpeciesDatabase {
    pub species: Vec<SpeciesProfile>,
    pub species_by_name: std::collections::HashMap<String, SpeciesId>,
    pub next_id: u32,
}

impl SpeciesDatabase {
    pub fn new() -> Self {
        Self { 
            species: Vec::new(),
            species_by_name: std::collections::HashMap::new(),
            next_id: 1,
        }
    }
}

pub struct FoodWeb {
    pub relationships: std::collections::HashMap<SpeciesId, std::collections::HashSet<SpeciesId>>,
}

pub trait WildlifeSimulationService: Send + Sync {
    fn food_availability(&self, env: &EnvironmentalFactors, species: &SpeciesId) -> f32;
    fn update(&self, creature: &mut WildlifeCreatureCore, dt: f32, env: &EnvironmentalFactors, profile: &SpeciesProfile);
    fn predator_nearby(&self, env: &EnvironmentalFactors, pos: [f32; 3]) -> bool;
    fn apply_damage(&self, creature: &mut WildlifeCreatureCore, amount: f32);
    fn apply_heal(&self, creature: &mut WildlifeCreatureCore, amount: f32);
    fn apply_eat(&self, creature: &mut WildlifeCreatureCore, amount: f32);
}

pub trait VitalitySimulationService: Send + Sync {
    fn update_vitality(&self, vitality: &mut crate::vitality_types::VitalityComponent, exertion_delta: f32, dt: f32);
    fn update_vitality_with_thermal(&self, vitality: &mut crate::vitality_types::VitalityComponent, thermal: &crate::ThermalComponent, exertion_delta: f32, dt: f32);
    fn calculate_exhaustion_malus(&self, exhaustion: f32) -> f32;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WildlifeNeeds {
    pub thirst: f32,
    pub hunger: f32,
    pub energy: f32,
}

impl Default for WildlifeNeeds {
    fn default() -> Self {
        Self {
            thirst: 0.0,
            hunger: 0.0,
            energy: 100.0,
        }
    }
}
