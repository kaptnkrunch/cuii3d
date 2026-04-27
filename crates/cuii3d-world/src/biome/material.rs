//! Biome Material System — Texture blending based on humidity and environmental factors.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Material properties for biome rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiomeMaterial {
    /// Base albedo color.
    pub albedo: Vec3,
    /// Roughness value (0.0 = mirror, 1.0 = matte).
    pub roughness: f32,
    /// Metallic value (0.0 = non-metal, 1.0 = full metal).
    pub metallic: f32,
    /// Normal map strength.
    pub normal_strength: f32,
    /// Height map scale.
    pub height_scale: f32,
    /// Emissive color.
    pub emissive: Vec3,
    /// Layer weights for texture blending.
    pub layer_weights: [f32; 4],
}

impl Default for BiomeMaterial {
    fn default() -> Self {
        Self {
            albedo: Vec3::new(0.5, 0.5, 0.5),
            roughness: 0.5,
            metallic: 0.0,
            normal_strength: 1.0,
            height_scale: 0.1,
            emissive: Vec3::ZERO,
            layer_weights: [0.25, 0.25, 0.25, 0.25],
        }
    }
}

impl BiomeMaterial {
    /// Create a new biome material with specified albedo.
    pub fn new(albedo: Vec3) -> Self {
        Self {
            albedo,
            ..Self::default()
        }
    }

    /// Blend between two materials based on a factor (0.0 to 1.0).
    pub fn blend(&self, other: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let one_minus_t = 1.0 - t;

        Self {
            albedo: self.albedo * one_minus_t + other.albedo * t,
            roughness: self.roughness * one_minus_t + other.roughness * t,
            metallic: self.metallic * one_minus_t + other.metallic * t,
            normal_strength: self.normal_strength * one_minus_t + other.normal_strength * t,
            height_scale: self.height_scale * one_minus_t + other.height_scale * t,
            emissive: self.emissive * one_minus_t + other.emissive * t,
            layer_weights: self
                .layer_weights
                .iter()
                .zip(other.layer_weights.iter())
                .map(|(a, b)| a * one_minus_t + b * t)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or(self.layer_weights),
        }
    }

    /// Apply humidity-based morphing to material properties.
    /// Higher humidity makes materials appear more weathered/vegetated.
    pub fn apply_humidity_morph(&mut self, humidity: f32) {
        let humidity = humidity.clamp(0.0, 1.0);

        // Increase roughness slightly with humidity (wetter = less reflective)
        self.roughness = self.roughness * (1.0 - humidity * 0.1);

        // Increase normal strength with humidity (more detail when wet)
        self.normal_strength = (1.0 - humidity * 0.3).max(0.3);

        // Reduce metallic slightly with humidity (oxidation effect)
        self.metallic = self.metallic * (1.0 - humidity * 0.05);

        // Increase height scale with humidity (more erosion detail)
        self.height_scale = self.height_scale * (1.0 + humidity * 0.2);
    }

    /// Blend materials based on multiple biome factors including humidity.
    pub fn blend_from_biomes(
        materials: &[Self],
        humidity: f32,
        temperature: f32,
    ) -> Self {
        if materials.is_empty() {
            return Self::default();
        }

        if materials.len() == 1 {
            let mut result = materials[0].clone();
            result.apply_humidity_morph(humidity);
            return result;
        }

        // Simple blending based on temperature and humidity
        let t_index = ((temperature + 30.0) / 80.0 * (materials.len() - 1) as f32)
            .clamp(0.0, (materials.len() - 1) as f32)
            .round() as usize;
        let h_index = ((humidity) / 100.0 * (materials.len() - 1) as f32)
            .clamp(0.0, (materials.len() - 1) as f32)
            .round() as usize;

        let base_index = t_index.min(h_index).min(materials.len() - 1);
        let mut result = materials[base_index].clone();
        result.apply_humidity_morph(humidity);

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_blend() {
        let mat1 = BiomeMaterial::new(Vec3::new(1.0, 0.0, 0.0));
        let mat2 = BiomeMaterial::new(Vec3::new(0.0, 0.0, 1.0));
        let blended = mat1.blend(&mat2, 0.5);
        assert!((blended.albedo.x - 0.5).abs() < f32::EPSILON);
        assert!((blended.albedo.z - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_humidity_morph() {
        let mut mat = BiomeMaterial::new(Vec3::ONE);
        let original_roughness = mat.roughness;
        mat.apply_humidity_morph(0.8);
        assert!(mat.roughness < original_roughness);
    }
}