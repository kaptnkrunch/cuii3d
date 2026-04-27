//! Ecological and planting definitions for the Cuii3D engine.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlantEcology {
    #[default]
    Forest,
    Grassland,
    Desert,
    Tundra,
    Wetland,
    Savanna,
    Taiga,
    Coastal,
    Urban,
}


/// Ecological moisture profile - distinct curves per ecology.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EcologicalMoistureProfile {
    pub min_moisture: f32,   // 0.0 = completely dry
    pub max_moisture: f32,   // 1.0 = fully saturated
    pub ignition_delay: f32, // Multiplier: wetter = harder to ignite
    pub burn_rate: f32,      // How fast it burns once ignited
}

impl EcologicalMoistureProfile {
    pub fn for_ecology(ecology: PlantEcology) -> Self {
        match ecology {
            PlantEcology::Forest => Self { min_moisture: 0.2, max_moisture: 0.8, ignition_delay: 1.5, burn_rate: 0.5 },
            PlantEcology::Grassland => Self { min_moisture: 0.1, max_moisture: 0.6, ignition_delay: 1.0, burn_rate: 0.8 },
            PlantEcology::Desert => Self { min_moisture: 0.0, max_moisture: 0.2, ignition_delay: 0.5, burn_rate: 0.3 },
            PlantEcology::Tundra => Self { min_moisture: 0.3, max_moisture: 0.7, ignition_delay: 2.0, burn_rate: 0.4 },
            PlantEcology::Wetland => Self { min_moisture: 0.5, max_moisture: 1.0, ignition_delay: 3.0, burn_rate: 0.2 },
            PlantEcology::Savanna => Self { min_moisture: 0.1, max_moisture: 0.5, ignition_delay: 1.2, burn_rate: 0.7 },
            PlantEcology::Taiga => Self { min_moisture: 0.2, max_moisture: 0.7, ignition_delay: 1.7, burn_rate: 0.6 },
            PlantEcology::Coastal => Self { min_moisture: 0.3, max_moisture: 0.8, ignition_delay: 1.8, burn_rate: 0.5 },
            PlantEcology::Urban => Self { min_moisture: 0.0, max_moisture: 0.4, ignition_delay: 1.0, burn_rate: 0.9 },
        }
    }
}
