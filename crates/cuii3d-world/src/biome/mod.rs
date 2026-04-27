//! Biome System — Procedural biome generation, material mapping, and blending.

pub mod biome;
pub mod material;
pub mod biome_generator;
pub mod map;
pub mod hydration;

pub use biome::{Biome, BiomeRequirements, BiomeType, FactionBiomes, WeatherState};
pub use biome_generator::{
    BiomalLOD, BiomeChunk, BiomeGenerator, ChunkManager, WorleyConfig, WorleyNoise,
};
pub use map::{BiomeBlend, BiomeBlending, BiomeMap};
pub use hydration::{HydrationSystem, HumidityField, WaterPool};
