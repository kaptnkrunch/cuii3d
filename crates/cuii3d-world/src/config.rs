//! World configuration settings.
//!
//! Centralizes all tunable parameters for the world simulation to avoid magic numbers
//! and enable runtime configuration loading.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BiomeGenConfig {
    pub chunk_size: usize,
    pub world_scale: f32,
    pub lat_scale: f32,
    pub hum_scale: f32,
    pub temp_base: f32,
    pub temp_variation: f32,
    pub temp_min: f32,
    pub temp_max: f32,
    pub hum_base: f32,
    pub hum_variation: f32,
    pub hum_min: f32,
    pub hum_max: f32,
}

impl Default for BiomeGenConfig {
    fn default() -> Self {
        Self {
            chunk_size: 256,
            world_scale: 0.005,
            lat_scale: 0.003,
            hum_scale: 0.004,
            temp_base: 20.0,
            temp_variation: 20.0,
            temp_min: -30.0,
            temp_max: 50.0,
            hum_base: 50.0,
            hum_variation: 30.0,
            hum_min: 0.0,
            hum_max: 100.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldConfig {
    // --- Morphable Settings ---
    pub max_morph_targets: usize,
    pub domain_warp_strength: f32,
    pub height_max: f32,
 
    // --- Deformable Terrain ---
    pub deform_layer_primitive_limit: usize,
    pub max_deform_layers: usize,
 
    // --- Biome Generation ---
    pub biome: BiomeGenConfig,
 
    // --- Hydration ---
    pub min_pool_size: f32,
    pub merge_threshold: f32,
    pub moisture_radius: f32,
    pub evaporation_rate: f32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            max_morph_targets: 8,
            domain_warp_strength: 0.35,
            height_max: 512.0,
            deform_layer_primitive_limit: 32,
            max_deform_layers: 8,
            biome: BiomeGenConfig::default(),
            min_pool_size: 10.0,
            merge_threshold: 5.0,
            moisture_radius: 32.0,
            evaporation_rate: 0.01,
        }
    }
}
