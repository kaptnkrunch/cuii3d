//! Plant Species Library
//! Provides predefined species mappings for different biomes.

use crate::planting::{PlantSpecies, GeneticTraits};
use crate::planting::l_system::LSystem;
use cuii3d_common::PlantEcology;
use crate::biome::BiomeType;

pub fn get_species_for_biome(biome: BiomeType) -> PlantSpecies {
    match biome {
        BiomeType::Forest => PlantSpecies {
            name: "Ancient Oak".to_string(),
            ecology: PlantEcology::Forest,
            age: 50.0,
            health: 1.0,
            genetic: GeneticTraits {
                max_height: 15.0,
                canopy_spread: 8.0,
                ..GeneticTraits::default()
            },
            lsystem: LSystem::new("F[+F][-F]F", 3, 2.0, 1.0, 0.2),
            sdf_parts: Vec::new(),
            material_id: 1,
        },
        BiomeType::Desert => PlantSpecies {
            name: "Saguaro Cactus".to_string(),
            ecology: PlantEcology::Desert,
            age: 20.0,
            health: 1.0,
            genetic: GeneticTraits {
                max_height: 6.0,
                canopy_spread: 1.0,
                ..GeneticTraits::default()
            },
            lsystem: LSystem::new("F[+F][-F]", 2, 3.0, 1.0, 0.1),
            sdf_parts: Vec::new(),
            material_id: 2,
        },
        BiomeType::Tundra => PlantSpecies {
            name: "Arctic Willow".to_string(),
            ecology: PlantEcology::Tundra,
            age: 10.0,
            health: 1.0,
            genetic: GeneticTraits {
                max_height: 1.5,
                canopy_spread: 2.0,
                ..GeneticTraits::default()
            },
            lsystem: LSystem::new("F[+F][-F]", 1, 0.5, 1.0, 0.3),
            sdf_parts: Vec::new(),
            material_id: 3,
        },
        _ => PlantSpecies {
            name: "Common Scrub".to_string(),
            ecology: PlantEcology::Grassland,
            age: 5.0,
            health: 1.0,
            genetic: GeneticTraits::default(),
            lsystem: LSystem::new("F", 1, 1.0, 1.0, 0.1),
            sdf_parts: Vec::new(),
            material_id: 0,
        },
    }
}
