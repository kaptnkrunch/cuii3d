use cuii3d_common::wildlife_types::{
    Season, ModelType, SizeCategory, ActivityPattern, BiomeRequirements, BehaviorProfile,
    GeneticTemplate, SpeciesId, WildlifeCreatureCore, EnvironmentalFactors,
    AnimalCategory, SpeciesProfile, TrophicLevel, SpeciesDatabase, CreatureAIState,
};
use cuii3d_ecs::Handle;
use std::collections::HashMap;
use glam::Vec3;

pub fn default_season() -> Season {
    Season::Summer
}

pub fn create_wildlife_handle<T>(id: u64) -> Handle<T> {
    Handle::new(id.try_into().unwrap())
}

pub fn default_wildlife_handle<T>() -> Handle<T> {
    Handle::new(0)
}

pub fn create_wildlife_creature(id: u64, species_id: SpeciesId, position: Vec3) -> WildlifeCreatureCore {
    WildlifeCreatureCore {
        id,
        species_id,
        position: position.into(),
        velocity: Vec3::ZERO.into(),
        health: 100.0,
        max_health: 100.0,
        energy: 100.0,
        age: 0.0,
        target: None,
        state: CreatureAIState::Idle,
        needs: [50.0, 50.0, 50.0, 50.0, 0.0, 0.0, 50.0],
        hunger: 0.0,
        thirst: 0.0,
        rotation: [0.0, 0.0, 0.0, 1.0],
        locomotion: cuii3d_common::types::LocomotionState::default(),
    }
}

pub fn default_environmental_factors() -> EnvironmentalFactors {
    EnvironmentalFactors {
        temperature: 20.0,
        humidity: 50.0,
        biomass_density: 0.5,
        predator_presence: 0.1,
        light_level: 1.0,
        wind_vector: [0.0; 3],
        precipitation: 0.0,
        time_of_day: 12.0,
        season: Season::Summer,
    }
}

pub fn create_food_web() -> cuii3d_common::wildlife_types::FoodWeb {

    let mut relationships = HashMap::new();
    relationships.insert(SpeciesId(1), std::collections::HashSet::new());
    relationships.insert(SpeciesId(2), std::collections::HashSet::new());
    relationships.insert(SpeciesId(3), [SpeciesId(1), SpeciesId(2)].into_iter().collect());
    relationships.insert(SpeciesId(4), [SpeciesId(1), SpeciesId(2), SpeciesId(3)].into_iter().collect());
    cuii3d_common::wildlife_types::FoodWeb { relationships }
}

pub fn create_wildlife_species(id: SpeciesId, name: &str, category: AnimalCategory) -> SpeciesProfile {
    SpeciesProfile {
        id,
        name: name.to_string(),
        category,
        trophic_level: TrophicLevel::Herbivore,
        base_health: 100.0,
        base_speed: 5.0,
        speed: 5.0,
        health: 100.0,
        damage: 0.0,
        detection_range: 30.0,
        fear_radius: 15.0,
        model_type: ModelType::Standard,
        size_category: SizeCategory::Small,
        activity: ActivityPattern::Diurnal,
        biome_reqs: default_biome_requirements(),
        biome_requirements: default_biome_requirements(),
        behavior: default_behavior_profile(),
        genetics: default_genetic_template(),
    }
}

pub fn default_biome_requirements() -> BiomeRequirements {
    BiomeRequirements {
        min_temp: -10.0,
        max_temp: 40.0,
        min_humidity: 0.2,
        max_humidity: 0.8,
        required_biomes: Vec::new(),
        required_foliage: 0.0,
    }

}

pub fn default_behavior_profile() -> BehaviorProfile {
    BehaviorProfile {
        aggression: 0.1,
        curiosity: 0.5,
        fear: 0.3,
        sociality: 0.3,
        activity_pattern: ActivityPattern::Diurnal,
        flock_herd_size: (1, 1),
        fear_radius: 15.0,
        detection_range: 30.0,
        attack_range: None,
        territory_size: None,
        den_requirement: false,
        migration_enabled: false,
        migration_distance: 0.0,
    }

}

pub fn default_genetic_template() -> GeneticTemplate {
    GeneticTemplate {
        mutation_rate: 0.05,
        dominant_traits: 0,
        base_vitality: 100.0,
        base_stats: [100.0; 8],
        variance: 0.2,
        base_health: 100.0,
        base_speed: 5.0,
        base_damage: 0.0,
        size_variance: 0.2,
        color_variations: vec!["default".to_string()],
        traits: Vec::new(),
    }
}

pub fn create_species_database() -> SpeciesDatabase {
    SpeciesDatabase {
        species: Vec::new(),
        species_by_name: std::collections::HashMap::new(),
        next_id: 1,
    }
}
