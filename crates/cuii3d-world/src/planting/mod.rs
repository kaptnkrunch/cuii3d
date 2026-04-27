use crate::sdf_utils::SdfUtils;
use cuii3d_common::sdf_types::SdfPrimitive;
use cuii3d_common::{PlantEcology};
use glam::{Vec3, Quat};
pub mod l_system;
pub mod library;

/// Genetic / trait parameters that vary by ecology and species.
#[derive(Debug, Clone)]
pub struct GeneticTraits {
    pub growth_rate: f32,         // per-year biomass increase
    pub max_height: f32,          // meters
    pub canopy_spread: f32,       // horizontal spread at maturity
    pub drought_tolerance: f32,   // 0..1
    pub nutrient_efficiency: f32, // 0..1
    pub leaf_angle: f32,          // average inclination from vertical
    pub branch_angle_mean: f32,   // radians; stochastic around this
    pub branch_angle_std: f32,    // randomness
}

/// Full plant species definition.
#[derive(Debug, Clone)]
pub struct PlantSpecies {
    pub name: String,
    pub ecology: PlantEcology,
    pub age: f32,
    pub health: f32, // 0..1
    pub genetic: GeneticTraits,
    pub lsystem: crate::planting::l_system::LSystem,
    pub sdf_parts: Vec<SdfPrimitive>,
    pub material_id: usize,
}

impl PlantSpecies {
    /// Generates SDF geometry based on the plant's L-system and genetic traits.
    pub fn generate_sdf_geometry(
        &mut self,
        tropisms: &[crate::planting::l_system::Tropism],
    ) -> Vec<SdfPrimitive> {
        let growth = self.lsystem.generate(tropisms);
        let mut primitives = Vec::new();

        for transform in growth.transforms {
            let a = transform.position;
              let b = Vec3::from(transform.position) + (Quat::from_array(transform.rotation) * glam::Vec3::Z) * self.lsystem.length;

            let emissive = glam::Vec3::ZERO;

             primitives.push(SdfUtils::capsule(a.into(), b.into(), transform.scale[0], emissive.into()));
        }

        primitives
    }
}


impl Default for GeneticTraits {
    fn default() -> Self {
        Self {
            growth_rate: 1.0,
            max_height: 5.0,
            canopy_spread: 3.0,
            drought_tolerance: 0.5,
            nutrient_efficiency: 0.5,
            leaf_angle: 0.2,
            branch_angle_mean: 0.35,
            branch_angle_std: 0.05,
        }
    }
}

// Rust guideline compliant 2026-02-21

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ecological_moisture_profile_values() {
        use cuii3d_common::EcologicalMoistureProfile;
        let desert = EcologicalMoistureProfile::for_ecology(PlantEcology::Desert);
        assert_eq!(desert.min_moisture, 0.05);
        assert_eq!(desert.max_moisture, 0.25);
        assert_eq!(desert.ignition_delay, 3.0);
        assert_eq!(desert.burn_rate, 2.0);

        let wetland = EcologicalMoistureProfile::for_ecology(PlantEcology::Wetland);
        assert_eq!(wetland.min_moisture, 0.7);
        assert_eq!(wetland.max_moisture, 1.0);
        assert_eq!(wetland.ignition_delay, 5.0);
        assert_eq!(wetland.burn_rate, 0.5);
    }

    #[test]
    fn test_linear_interpolation() {
        use cuii3d_common::EcologicalMoistureProfile;
        let profile = EcologicalMoistureProfile {
            min_moisture: 0.2,
            max_moisture: 0.8,
            ignition_delay: 1.0,
            burn_rate: 1.0,
        };

        // Humidity 0% -> min_moisture
        assert!((cuii3d_math::distributions::calculate_linear_interpolation(profile.min_moisture, profile.max_moisture, 0.0) - 0.2).abs() < 1e-6);
        // Humidity 100% -> max_moisture
        assert!((cuii3d_math::distributions::calculate_linear_interpolation(profile.min_moisture, profile.max_moisture, 100.0) - 0.8).abs() < 1e-6);
        // Humidity 50% -> midpoint
        assert!((cuii3d_math::distributions::calculate_linear_interpolation(profile.min_moisture, profile.max_moisture, 50.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_generate_sdf_geometry() {
        let mut species = PlantSpecies {
            name: "Test Plant".to_string(),
            ecology: PlantEcology::Forest,
            age: 1.0,
            health: 1.0,
            genetic: GeneticTraits::default(),
            lsystem: LSystem::new("F", 1, 25.0, 1.0, 0.1),
            sdf_parts: Vec::new(),
            material_id: 0,
        };

        let sdf = species.generate_sdf_geometry(&[]);
        assert!(!sdf.is_empty());

        // First primitive should be a capsule from (0,0,0) to (0,0,1)
        let first = &sdf[0];
            assert_eq!(first.kind, cuii3d_common::sdf_types::SdfKind::Capsule);

        assert_eq!(first.center.truncate(), glam::Vec3::ZERO);
        assert_eq!(first.params.truncate(), glam::Vec3::Z);
        assert_eq!(first.params.w, 0.1);
    }
}
