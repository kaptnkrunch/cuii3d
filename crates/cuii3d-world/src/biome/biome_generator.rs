//! Fractal Biome Generation — Seed-based procedural biome mapping with pre-baked chunks and LOD.
//!
//! ## Developer Notes
//! - Hybrid noise: Simplex for macro (temperature, humidity), Worley for micro (boundaries)
//! - Pre-baked chunks: 256x256 tiles, regenerate on seed change only
//! - LOD blending: different octave counts per distance
//! - Memory target: ~4MB per biome map at 1024x1024

use std::collections::HashMap;

use glam::Vec2;

use super::{Biome, BiomeType};
use crate::noise::SimplexNoise;
use crate::terrain::TerrainConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomalLOD {
    LOD0,
    LOD1,
    LOD2,
    LOD3,
}

impl BiomalLOD {
    pub fn octaves(&self) -> u32 {
        match self {
            BiomalLOD::LOD0 => 8,
            BiomalLOD::LOD1 => 6,
            BiomalLOD::LOD2 => 4,
            BiomalLOD::LOD3 => 2,
        }
    }

    pub fn from_distance(dist: f32) -> Self {
        if dist < 100.0 {
            BiomalLOD::LOD0
        } else if dist < 200.0 {
            BiomalLOD::LOD1
        } else if dist < 400.0 {
            BiomalLOD::LOD2
        } else {
            BiomalLOD::LOD3
        }
    }
}

#[derive(Debug, Clone)]
pub struct BiomeChunk {
    pub x: i32,
    pub z: i32,
    pub chunk_size: usize,
    pub temperature: Vec<f32>,
    pub humidity: Vec<f32>,
    pub boundary: Vec<f32>,
    pub biome_indices: Vec<u32>,
    pub seed: u64,
}

impl BiomeChunk {
    pub fn new(x: i32, z: i32, seed: u64, chunk_size: usize) -> Self {
        let total = chunk_size * chunk_size;
 
        Self {
            x,
            z,
            chunk_size,
            temperature: Vec::with_capacity(total),
            humidity: Vec::with_capacity(total),
            boundary: Vec::with_capacity(total),
            biome_indices: Vec::with_capacity(total),
            seed,
        }
    }


    pub fn generate(
        &mut self,
        simplex: &SimplexNoise,
        worley: &WorleyNoise,
        biomes: &[Biome],
        default_biome: BiomeType,
        config: &crate::config::BiomeGenConfig,
    ) {
        let chunk_size = self.chunk_size;
 
        let base_x = self.x as f32 * chunk_size as f32;
        let base_z = self.z as f32 * chunk_size as f32;
 
        for z in 0..chunk_size {
            for x in 0..chunk_size {
                let world_x = (base_x + x as f32) * config.world_scale;
                let world_z = (base_z + z as f32) * config.world_scale;
 
                let temp = generate_temperature(simplex, world_x, world_z, self.seed, 8, config);
                let hum = generate_humidity(simplex, world_x, world_z, self.seed, 8, config);
                let bdry = worley.sample(world_x, world_z);
 
                self.temperature.push(temp);
                self.humidity.push(hum);
                self.boundary.push(bdry);
            }
        }
 
        self.assign_biomes(biomes, default_biome);
    }


    fn assign_biomes(&mut self, biomes: &[Biome], default_biome: BiomeType) {
        for i in 0..self.temperature.len() {
            let temp = self.temperature[i];
            let hum = self.humidity[i];
            let bdry = self.boundary[i];

            let biome = classify_biome(temp, hum, bdry, biomes, default_biome);
            self.biome_indices.push(biome as u32);
        }
    }

    pub fn get_biome_at(&self, local_x: usize, local_y: usize) -> Option<BiomeType> {
        let chunk_size = self.chunk_size;
        if local_x >= chunk_size || local_y >= chunk_size {
            return None;
        }
        let idx = local_y * chunk_size + local_x;
        self.biome_indices
            .get(idx)
            .map(|&i| BiomeType::from_index(i as u32))
    }

    pub fn sample_biome_values(&self, world_pos: Vec2) -> (f32, f32, f32) {
        let chunk_size = self.chunk_size;
        let chunk_size_f = chunk_size as f32;
 
        let local_x = ((world_pos.x % chunk_size_f).abs() * (chunk_size_f - 1.0)) as usize;
        let local_y = ((world_pos.y % chunk_size_f).abs() * (chunk_size_f - 1.0)) as usize;
        let idx = local_y.min(chunk_size - 1) * chunk_size + local_x.min(chunk_size - 1);
 
        let temp = self.temperature.get(idx).copied().unwrap_or(20.0);
        let hum = self.humidity.get(idx).copied().unwrap_or(50.0);
        let bdry = self.boundary.get(idx).copied().unwrap_or(0.0);
 
        (temp, hum, bdry)
    }

}

impl BiomeType {
    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => BiomeType::Forest,
            1 => BiomeType::Grassland,
            2 => BiomeType::Desert,
            3 => BiomeType::Tundra,
            4 => BiomeType::Swamp,
            5 => BiomeType::Mountain,
            6 => BiomeType::Coastal,
            7 => BiomeType::Urban,
            8 => BiomeType::Industrial,
            _ => BiomeType::Grassland,
        }
    }

    pub fn to_index(&self) -> u32 {
        match self {
            BiomeType::Forest => 0,
            BiomeType::Grassland => 1,
            BiomeType::Desert => 2,
            BiomeType::Tundra => 3,
            BiomeType::Swamp => 4,
            BiomeType::Mountain => 5,
            BiomeType::Coastal => 6,
            BiomeType::Urban => 7,
            BiomeType::Industrial => 8,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WorleyConfig {
    pub cell_size: f32,
    pub jitter: f32,
    pub seed: u64,
}

impl WorleyConfig {
    pub fn new(seed: u64) -> Self {
        Self {
            cell_size: 32.0,
            jitter: 1.0,
            seed,
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorleyNoise {
    config: WorleyConfig,
    points: Vec<Vec2>,
}

impl WorleyNoise {
    pub fn new(config: WorleyConfig) -> Self {
        Self {
            config,
            points: Vec::new(),
        }
    }

    pub fn with_seed(seed: u64) -> Self {
        Self::new(WorleyConfig::new(seed))
    }

    pub fn generate_grid(&mut self, viewport_width: f32, viewport_height: f32) {
        let cell_size = self.config.cell_size;
        let cells_x = (viewport_width / cell_size).ceil() as usize + 1;
        let cells_y = (viewport_height / cell_size).ceil() as usize + 1;

        self.points.clear();
        self.points.reserve(cells_x * cells_y);

        for gy in 0..cells_y {
            for gx in 0..cells_x {
                let cell_hash = worley_hash(gx as i32, gy as i32, self.config.seed);
                let px = gx as f32 * cell_size
                    + ((cell_hash % 1000) as f32 / 1000.0) * self.config.jitter * cell_size;
                let py = gy as f32 * cell_size
                    + (((cell_hash >> 10) % 1000) as f32 / 1000.0) * self.config.jitter * cell_size;
                self.points.push(Vec2::new(px, py));
            }
        }
    }

    pub fn sample(&self, x: f32, y: f32) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }

        let cell_size = self.config.cell_size;
        let gx = (x / cell_size).floor() as i32;
        let gy = (y / cell_size).floor() as i32;

        let cells_x = (self.points.len() as f32).sqrt() as i32;
        let idx00 = gy * cells_x + gx;
        let idx10 = idx00 + 1;
        let idx01 = idx00 + cells_x;
        let idx11 = idx00 + cells_x + 1;

        let mut min_dist = f32::MAX;

        for idx in [idx00, idx10, idx01, idx11] {
            if idx >= 0 && idx < self.points.len() as i32 {
                let pt = self.points[idx as usize];
                 let dist = (Vec2::new(x, y) - pt).length();
                min_dist = min_dist.min(dist);
            }
        }

        min_dist / (cell_size * 1.5)
    }

    pub fn sample_fbm(&self, x: f32, y: f32, octaves: u32) -> f32 {
        let mut total = 0.0;
        let mut freq = 1.0;
        let mut amp = 1.0;
        let mut max_val = 0.0;

        for _ in 0..octaves {
            total += amp * self.sample(x * freq, y * freq);
            max_val += amp;
            amp *= 0.5;
            freq *= 2.0;
        }

        if max_val > 0.0 {
            total / max_val
        } else {
            0.0
        }
    }
}

fn worley_hash(x: i32, y: i32, seed: u64) -> u32 {
    let h = (x as u64 ^ seed)
        .wrapping_mul(0x9E3779B9)
        .wrapping_add((y as u64).wrapping_mul(0x6C62272E));
    ((h ^ (h >> 15)) & 0xFFFFFFFF) as u32
}

pub struct ChunkManager {
    config: crate::config::WorldConfig,
    chunks: HashMap<(i32, i32), BiomeChunk>,
    seed: u64,
    simplex: SimplexNoise,
    worley: WorleyNoise,
    loaded_chunks: Vec<(i32, i32)>,
    max_chunks: usize,
}

impl ChunkManager {
    pub fn new(seed: u64, config: crate::config::WorldConfig) -> Self {
        let mut worley = WorleyNoise::with_seed(seed);
        worley.generate_grid(1024.0, 1024.0);
 
        Self {
            config,
            chunks: HashMap::new(),
            seed,
            simplex: SimplexNoise::new(seed),
            worley,
            loaded_chunks: Vec::new(),
            max_chunks: 256,
        }
    }


    pub fn get_or_generate_chunk(
        &mut self,
        cx: i32,
        cz: i32,
        biomes: &[Biome],
        default_biome: BiomeType,
    ) -> &BiomeChunk {
        if !self.chunks.contains_key(&(cx, cz)) {
            let mut chunk = BiomeChunk::new(cx, cz, self.seed, self.config.biome.chunk_size);
            chunk.generate(&self.simplex, &self.worley, biomes, default_biome, &self.config.biome);
 
            if self.loaded_chunks.len() >= self.max_chunks {
                if !self.loaded_chunks.is_empty() {
                    let old = self.loaded_chunks.remove(0);
                    self.chunks.remove(&old);
                }
            }
            self.loaded_chunks.push((cx, cz));
            self.chunks.insert((cx, cz), chunk);
        }
        self.chunks.get(&(cx, cz)).unwrap()
    }


    pub fn query_biome(
        &mut self,
        world_pos: Vec2,
        _dist: f32,
        biomes: &[Biome],
        default: BiomeType,
    ) -> BiomeType {
        let chunk_size = self.config.biome.chunk_size;
        let chunk_size_f = chunk_size as f32;
        let cx = (world_pos.x / chunk_size_f).floor() as i32;
        let cz = (world_pos.y / chunk_size_f).floor() as i32;
  
        let chunk = self.get_or_generate_chunk(cx, cz, biomes, default);
        let local_x = ((world_pos.x % chunk_size_f).abs() * (chunk_size_f - 1.0)) as usize;
        let local_z = ((world_pos.y % chunk_size_f).abs() * (chunk_size_f - 1.0)) as usize;
  
        chunk
            .get_biome_at(local_x.min(chunk_size - 1), local_z.min(chunk_size - 1))
            .unwrap_or(default)
    }



    pub fn query_biome_values(&mut self, world_pos: Vec2, _dist: f32) -> (f32, f32, f32) {
        let chunk_size_f = self.config.biome.chunk_size as f32;
        let cx = (world_pos.x / chunk_size_f).floor() as i32;
        let cz = (world_pos.y / chunk_size_f).floor() as i32;
  
        let chunk = self.get_or_generate_chunk(cx, cz, &[], BiomeType::Grassland);
        chunk.sample_biome_values(world_pos)
    }



    pub fn set_seed(&mut self, seed: u64) {
        if seed != self.seed {
            self.seed = seed;
            self.simplex = SimplexNoise::new(seed);
            self.worley = WorleyNoise::with_seed(seed);
            self.worley.generate_grid(1024.0, 1024.0);
            self.chunks.clear();
            self.loaded_chunks.clear();
        }
    }

    pub fn unload_distant_chunks(&mut self, center_x: f32, center_z: f32, radius: i32) {
        let chunk_size_f = self.config.biome.chunk_size as f32;
        let center_cx = (center_x / chunk_size_f).floor() as i32;
        let center_cz = (center_z / chunk_size_f).floor() as i32;
  
        self.chunks.retain(|(cx, cz), _| {
            let dx = (cx - center_cx).abs();
            let dz = (cz - center_cz).abs();
            dx <= radius && dz <= radius
        });
 
        self.loaded_chunks.retain(|(cx, cz)| {
            let dx = (cx - center_cx).abs();
            let dz = (cz - center_cz).abs();
            dx <= radius && dz <= radius
        });
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

pub struct BiomeGenerator {
    chunk_manager: ChunkManager,
    biomes: Vec<Biome>,
    default_biome: BiomeType,
}

impl BiomeGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            chunk_manager: ChunkManager::new(seed, crate::config::WorldConfig::default()),
            biomes: Vec::new(),
            default_biome: BiomeType::Grassland,
        }
    }

    pub fn generate_chunk(&mut self, cx: i32, cz: i32) {
        self.chunk_manager
            .get_or_generate_chunk(cx, cz, &self.biomes, self.default_biome);
    }

    pub fn query_biome(&mut self, world_pos: Vec2, dist_to_player: f32) -> BiomeType {
        let (temp, hum, bdry) = self.query_biome_values(world_pos, dist_to_player);
        classify_biome(temp, hum, bdry, &self.biomes, self.default_biome)
    }

    pub fn query_biome_values(&mut self, world_pos: Vec2, dist_to_player: f32) -> (f32, f32, f32) {
        let config = &self.chunk_manager.config.biome;
        let temp = self.sample_blended_noise(world_pos, dist_to_player, |s, x, y, sd, oct| {
            generate_temperature(s, x, y, sd, oct, config)
        });
        let hum = self.sample_blended_noise(world_pos, dist_to_player, |s, x, y, sd, oct| {
            generate_humidity(s, x, y, sd, oct, config)
        });
 
        // Boundary (Worley) is typically not blended across LODs in the same way,
        // but we can sample it from the chunk.
        let chunk_size_f = config.chunk_size as f32;
        let cx = (world_pos.x / chunk_size_f).floor() as i32;
        let cz = (world_pos.y / chunk_size_f).floor() as i32;
        let chunk =
            self.chunk_manager
                .get_or_generate_chunk(cx, cz, &self.biomes, self.default_biome);
        let bdry = chunk.sample_biome_values(world_pos).2;
 
        (temp, hum, bdry)
    }


    fn sample_blended_noise<F>(&self, world_pos: Vec2, dist: f32, noise_fn: F) -> f32
    where
        F: Fn(&SimplexNoise, f32, f32, u64, u32) -> f32,
    {
        let boundaries = [100.0, 200.0, 400.0];
        let lods = [
            BiomalLOD::LOD0,
            BiomalLOD::LOD1,
            BiomalLOD::LOD2,
            BiomalLOD::LOD3,
        ];
        let window = 10.0;

        for i in 0..boundaries.len() {
            let b = boundaries[i];
            if dist >= b - window / 2.0 && dist <= b + window / 2.0 {
                let t = (dist - (b - window / 2.0)) / window;
                let v1 = noise_fn(
                    &self.chunk_manager.simplex,
                    world_pos.x,
                    world_pos.y,
                    self.chunk_manager.seed,
                    lods[i].octaves(),
                );
                let v2 = noise_fn(
                    &self.chunk_manager.simplex,
                    world_pos.x,
                    world_pos.y,
                    self.chunk_manager.seed,
                    lods[i + 1].octaves(),
                );
                return v1 * (1.0 - t) + v2 * t;
            }
        }

        let lod = BiomalLOD::from_distance(dist);
        noise_fn(
            &self.chunk_manager.simplex,
            world_pos.x,
            world_pos.y,
            self.chunk_manager.seed,
            lod.octaves(),
        )
    }

    pub fn query_biome_blended(
        &mut self,
        world_pos: Vec2,
        dist_to_player: f32,
    ) -> (BiomeType, f32) {
        let (temp, hum, bdry) = self.query_biome_values(world_pos, dist_to_player);

        if bdry > 0.3 && bdry < 0.7 {
            let boundary_type = classify_biome(temp, hum, bdry, &self.biomes, self.default_biome);
             let blend_factor = cuii3d_math::distributions::calculate_linear_blend(bdry, 0.3, 0.4);
            return (boundary_type, blend_factor);
        }

        (
            classify_biome(temp, hum, bdry, &self.biomes, self.default_biome),
            0.0,
        )
    }

    pub fn set_seed(&mut self, seed: u64) {
        self.chunk_manager.set_seed(seed);
    }

    pub fn add_biome(&mut self, biome: Biome) {
        self.biomes.push(biome);
    }

    /// Get a biome with material applied for given conditions.
    pub fn get_biome_with_material(&self, temperature: f32, humidity: f32, altitude: f32) -> Option<Biome> {
        for biome in &self.biomes {
            if biome.matches_conditions(temperature, humidity, altitude) {
                let mut material = biome.material.clone();
                material.apply_humidity_morph(humidity);
                
                let mut result = biome.clone();
                result.material = material;
                return Some(result);
            }
        }
        None
    }

    pub fn unload_distant(&mut self, center_x: f32, center_z: f32, radius: i32) {
        self.chunk_manager
            .unload_distant_chunks(center_x, center_z, radius);
    }
    pub fn loaded_chunk_count(&self) -> usize {
        self.chunk_manager.chunk_count()
    }
}

fn generate_temperature(simplex: &SimplexNoise, x: f32, y: f32, _seed: u64, octaves: u32, config: &crate::config::BiomeGenConfig) -> f32 {
    let lat = y * config.lat_scale;
     let lat_effect = cuii3d_math::distributions::calculate_sine_offset(lat);
 
    let noise = simplex.octaves(x, y, 0.0, octaves);
    let variation = noise * config.temp_variation;
 
    (config.temp_base + lat_effect + variation).clamp(config.temp_min, config.temp_max)
}

fn generate_humidity(simplex: &SimplexNoise, x: f32, y: f32, _seed: u64, octaves: u32, config: &crate::config::BiomeGenConfig) -> f32 {
    let noise = simplex.octaves(x + 1000.0, y + 1000.0, 0.0, octaves);
    let variation = noise * config.hum_variation;
 
    (config.hum_base + variation).clamp(config.hum_min, config.hum_max)
}

fn classify_biome(
    temperature: f32,
    humidity: f32,
    boundary: f32,
    biomes: &[Biome],
    default: BiomeType,
) -> BiomeType {
    if boundary > 0.25 && boundary < 0.75 {
        return BiomeType::Coastal;
    }

    for biome in biomes {
        if biome.matches_conditions(temperature, humidity, 0.0) {
            // Update biome material with humidity morphing
            let mut material = biome.material.clone();
            material.apply_humidity_morph(humidity);
            
            // Return biome type (material can be updated separately if needed)
            return biome.biome_type.clone();
        }
    }

    default
}

pub fn generate_height_from_biome(
    world_pos: Vec2,
    seed: u64,
    biome: BiomeType,
    config: &TerrainConfig,
) -> f32 {
    let base_height = match biome {
        BiomeType::Desert => 30.0,
        BiomeType::Mountain => 80.0,
        BiomeType::Tundra => 10.0,
        _ => 20.0,
    };

    let noise = SimplexNoise::new(seed);
    let n = noise.get(world_pos.x * 0.01, world_pos.y * 0.01);
    let height = base_height + n * config.height_scale;

    height.clamp(0.0, config.height_scale * 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_worley_noise() {
        let mut worley = WorleyNoise::with_seed(42);
        worley.generate_grid(256.0, 256.0);

        let v = worley.sample(100.0, 100.0);
        assert!(v >= 0.0 && v <= 1.0);
    }

    #[test]
    fn test_biome_chunk_generation() {
        let simplex = SimplexNoise::new(42);
        let worley = WorleyNoise::with_seed(42);

        let mut chunk = BiomeChunk::new(0, 0, 42);
        chunk.generate(&simplex, &worley, &[], BiomeType::Grassland);

        assert_eq!(chunk.temperature.len(), 65536);
        assert_eq!(chunk.humidity.len(), 65536);
    }

    #[test]
    fn test_data_driven_classification() {
        let mut biomes = Vec::new();
        biomes.push(
            Biome::new(BiomeType::Forest, "Forest")
                .with_temperature_range(20.0, 30.0)
                .with_humidity_range(50.0, 70.0),
        );

        let default = BiomeType::Grassland;

        // Matches Forest
        let b1 = classify_biome(25.0, 60.0, 0.1, &biomes, default);
        assert_eq!(b1, BiomeType::Forest);

        // Doesn't match Forest -> Grassland
        let b2 = classify_biome(10.0, 10.0, 0.1, &biomes, default);
        assert_eq!(b2, BiomeType::Grassland);

        // Change config -> should change result
        biomes[0].temperature_range = (0.0, 15.0);
        let b3 = classify_biome(10.0, 10.0, 0.1, &biomes, default);
        // Wait, humidity still doesn't match (10 < 50)
        // Let's fix humidity too
        biomes[0].humidity_range = (0.0, 20.0);
        let b4 = classify_biome(10.0, 10.0, 0.1, &biomes, default);
        assert_eq!(b4, BiomeType::Forest);
    }

    #[test]
    fn test_lod_octaves() {
        assert_eq!(BiomalLOD::LOD0.octaves(), 8);
        assert_eq!(BiomalLOD::LOD1.octaves(), 6);
        assert_eq!(BiomalLOD::LOD2.octaves(), 4);
        assert_eq!(BiomalLOD::LOD3.octaves(), 2);
    }

    #[test]
    fn test_chunk_manager_seed_change() {
        let mut manager = ChunkManager::new(42);
        manager.get_or_generate_chunk(0, 0, &[], BiomeType::Grassland);
        assert_eq!(manager.chunk_count(), 1);

        manager.set_seed(123);
        assert_eq!(manager.chunk_count(), 0);
    }

    #[test]
    fn test_lod_blending() {
        let mut gen = BiomeGenerator::new(42);
        let pos = Vec2::new(10.0, 10.0);

        // Sample at LOD0 boundary (approx 100m)
        let val_low = gen.query_biome_values(pos, 90.0);
        let val_mid = gen.query_biome_values(pos, 100.0);
        let val_high = gen.query_biome_values(pos, 110.0);

        // The values should be different because octave count changes
        // Unless noise happens to be the same, but with 8 vs 6 octaves, it should vary.
        assert_ne!(val_low.0, val_high.0);

        // Check that mid is between low and high (approx)
        // This is a loose check since it's noise
        assert!(val_mid.0 >= val_low.0.min(val_high.0));
        assert!(val_mid.0 <= val_low.0.max(val_high.0));
    }
}

// Rust guideline compliant 2026-02-21
