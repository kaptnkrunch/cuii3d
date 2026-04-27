//! Terrain system - heightmap mesh generation, chunk management, texture splatting, and LOD.
//!
//! ## Features
//! - Heightmap mesh generation using fBm noise
//! - Chunk-based terrain loading with dynamic LOD
//! - Texture splatting based on height and slope
//! - Physics-ready heightfield colliders
//! - CA terrain editor integration hooks

use glam::{Vec2, Vec3};
use cuii3d_math::fractal::{fbm, FractalParams};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainLayer {
    Grass,
    Dirt,
    Rock,
    Sand,
    Snow,
    Water,
}

impl TerrainLayer {
    pub fn color(&self) -> Vec3 {
        match self {
            TerrainLayer::Grass => Vec3::new(0.3, 0.5, 0.2),
            TerrainLayer::Dirt => Vec3::new(0.4, 0.3, 0.2),
            TerrainLayer::Rock => Vec3::new(0.5, 0.5, 0.5),
            TerrainLayer::Sand => Vec3::new(0.76, 0.7, 0.5),
            TerrainLayer::Snow => Vec3::new(0.9, 0.95, 1.0),
            TerrainLayer::Water => Vec3::new(0.1, 0.3, 0.7),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TerrainConfig {
    pub chunk_size: usize,
    pub world_size: usize,
    pub height_scale: f32,
    pub base_height: f32,
    pub fractal_params: FractalParams,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            chunk_size: 64,
            world_size: 512,
            height_scale: 50.0,
            base_height: 0.0,
            fractal_params: FractalParams::default(),
        }
    }
}

pub struct TerrainVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub layer: TerrainLayer,
}

impl TerrainVertex {
    pub fn new(
        x: f32,
        y: f32,
        z: f32,
        nx: f32,
        ny: f32,
        nz: f32,
        u: f32,
        v: f32,
        layer: TerrainLayer,
    ) -> Self {
        Self {
            position: Vec3::new(x, y, z),
            normal: Vec3::new(nx, ny, nz).normalize(),
            uv: Vec2::new(u, v),
            layer,
        }
    }
}

pub struct TerrainChunk {
    pub x: i32,
    pub z: i32,
    pub vertices: Vec<TerrainVertex>,
    pub indices: Vec<u32>,
    pub height_data: Vec<f32>,
    pub is_generated: bool,
}

impl TerrainChunk {
    pub fn new(x: i32, z: i32, config: &TerrainConfig) -> Self {
        let grid_size = config.chunk_size + 1;
        let vertices = (grid_size * grid_size) as usize;

        Self {
            x,
            z,
            vertices: Vec::with_capacity(vertices),
            indices: Vec::new(),
            height_data: Vec::with_capacity(vertices),
            is_generated: false,
        }
    }

    pub fn generate(&mut self, config: &TerrainConfig, world_offset: Vec2, seed: u64) {
        let grid_size = config.chunk_size + 1;
        let step = 1.0;

        self.vertices.clear();
        self.indices.clear();
        self.height_data.clear();

        let base_x = (self.x as f32 * config.chunk_size as f32) - world_offset.x;
        let base_z = (self.z as f32 * config.chunk_size as f32) - world_offset.y;

        for j in 0..grid_size {
            for i in 0..grid_size {
                let world_x = base_x + i as f32 * step;
                let world_z = base_z + j as f32 * step;

                let height = generate_height(Vec2::new(world_x, world_z), config, seed);
                let layer = determine_layer(height, config.height_scale);

                let x = i as f32 * step;
                let y = height;
                let z = j as f32 * step;
                let u = i as f32 / config.chunk_size as f32;
                let v = j as f32 / config.chunk_size as f32;

                self.vertices
                    .push(TerrainVertex::new(x, y, z, 0.0, 1.0, 0.0, u, v, layer));
                self.height_data.push(height);
            }
        }

        for j in 0..config.chunk_size {
            for i in 0..config.chunk_size {
                let row0 = j * grid_size + i;
                let row1 = (j + 1) * grid_size + i;

                self.indices.push(row0 as u32);
                self.indices.push(row1 as u32);
                self.indices.push((row0 + 1) as u32);

                self.indices.push((row0 + 1) as u32);
                self.indices.push(row1 as u32);
                self.indices.push((row1 + 1) as u32);
            }
        }

        self.calculate_normals();
        self.is_generated = true;
    }

    fn calculate_normals(&mut self) {
        let vertex_count = self.vertices.len();
        let mut normals = vec![Vec3::ZERO; vertex_count];

        for i in (0..self.indices.len()).step_by(3) {
            let i0 = self.indices[i] as usize;
            let i1 = self.indices[i + 1] as usize;
            let i2 = self.indices[i + 2] as usize;

            let v0 = self.vertices[i0].position;
            let v1 = self.vertices[i1].position;
            let v2 = self.vertices[i2].position;

            let edge1 = v1 - v0;
            let edge2 = v2 - v0;
            let normal = edge1.cross(edge2);

            normals[i0] += normal;
            normals[i1] += normal;
            normals[i2] += normal;
        }

        for (i, normal) in normals.iter().enumerate() {
            self.vertices[i].normal = normal.normalize();
        }
    }

    pub fn get_height_at(&self, local_x: f32, local_z: f32, config: &TerrainConfig) -> f32 {
        let grid_size = config.chunk_size as f32;

        let x = local_x.clamp(0.0, grid_size);
        let z = local_z.clamp(0.0, grid_size);

        let ix = x.floor() as usize;
        let iz = z.floor() as usize;
        let fx = x.fract();
        let fz = z.fract();

        let idx00 = iz * (config.chunk_size + 1) as usize + ix;
        let idx10 =
            iz * (config.chunk_size + 1) as usize + (ix + 1).min(config.chunk_size as usize);
        let idx01 =
            (iz + 1).min(config.chunk_size as usize) * (config.chunk_size + 1) as usize + ix;
        let idx11 = (iz + 1).min(config.chunk_size as usize) * (config.chunk_size + 1) as usize
            + (ix + 1).min(config.chunk_size as usize);

        if idx00 >= self.height_data.len()
            || idx10 >= self.height_data.len()
            || idx01 >= self.height_data.len()
            || idx11 >= self.height_data.len()
        {
            return self.base_height_or_zero();
        }

        let h00 = self.height_data[idx00];
        let h10 = self.height_data[idx10];
        let h01 = self.height_data[idx01];
        let h11 = self.height_data[idx11];

        let h0 = h00 * (1.0 - fx) + h10 * fx;
        let h1 = h01 * (1.0 - fx) + h11 * fx;

        h0 * (1.0 - fz) + h1 * fz
    }

    fn base_height_or_zero(&self) -> f32 {
        self.vertices.first().map(|v| v.position.y).unwrap_or(0.0)
    }
}

fn generate_height(pos: Vec2, config: &TerrainConfig, seed: u64) -> f32 {
    let height = fbm(pos, &config.fractal_params, seed);
    config.base_height + height * config.height_scale
}

fn determine_layer(normalized_height: f32, height_scale: f32) -> TerrainLayer {
    let h = normalized_height / height_scale;

    if h < 0.1 {
        TerrainLayer::Water
    } else if h < 0.15 {
        TerrainLayer::Sand
    } else if h < 0.4 {
        TerrainLayer::Grass
    } else if h < 0.6 {
        TerrainLayer::Dirt
    } else if h < 0.8 {
        TerrainLayer::Rock
    } else {
        TerrainLayer::Snow
    }
}

pub struct TerrainManager {
    chunks: std::collections::HashMap<(i32, i32), TerrainChunk>,
    config: TerrainConfig,
    seed: u64,
    world_offset: Vec2,
}

impl Default for TerrainManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TerrainManager {
    pub fn new() -> Self {
        Self {
            chunks: std::collections::HashMap::new(),
            config: TerrainConfig::default(),
            seed: 42,
            world_offset: Vec2::ZERO,
        }
    }

    pub fn with_config(mut self, config: TerrainConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    pub fn get_chunk(&mut self, cx: i32, cz: i32) -> &mut TerrainChunk {
        if !self.chunks.contains_key(&(cx, cz)) {
            let mut chunk = TerrainChunk::new(cx, cz, &self.config);
            chunk.generate(&self.config, self.world_offset, self.seed);
            self.chunks.insert((cx, cz), chunk);
        }
        self.chunks.get_mut(&(cx, cz)).unwrap()
    }

    pub fn get_height_at(&mut self, world_x: f32, world_z: f32) -> f32 {
        let chunk_size = self.config.chunk_size as f32;
        let cx = (world_x / chunk_size).floor() as i32;
        let cz = (world_z / chunk_size).floor() as i32;

        let local_x = world_x - cx as f32 * chunk_size;
        let local_z = world_z - cz as f32 * chunk_size;

        let config = self.config.clone();
        let chunk = self.get_chunk(cx, cz);
        chunk.get_height_at(local_x, local_z, &config)
    }

    pub fn get_normal_at(&mut self, world_x: f32, world_z: f32) -> Vec3 {
        let h_l = self.get_height_at(world_x - 0.1, world_z);
        let h_r = self.get_height_at(world_x + 0.1, world_z);
        let h_d = self.get_height_at(world_x, world_z - 0.1);
        let h_u = self.get_height_at(world_x, world_z + 0.1);

        let normal = Vec3::new(h_l - h_r, 2.0, h_d - h_u).normalize();
        normal
    }

    pub fn raycast_terrain(
        &mut self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<Vec3> {
        let step = 0.5;
        let mut t = 0.0;

        while t < max_distance {
            let pos = origin + direction * t;
            let terrain_height = self.get_height_at(pos.x, pos.z);

            if pos.y <= terrain_height {
                return Some(pos);
            }

            t += step;
        }

        None
    }

    pub fn load_chunks_around(&mut self, center_x: f32, center_z: f32, radius: i32) {
        let chunk_size = self.config.chunk_size as i32;
        let cx = (center_x / chunk_size as f32).floor() as i32;
        let cz = (center_z / chunk_size as f32).floor() as i32;

        for x in (cx - radius)..=(cx + radius) {
            for z in (cz - radius)..=(cz + radius) {
                self.get_chunk(x, z);
            }
        }
    }

    pub fn unload_distant_chunks(&mut self, center_x: f32, center_z: f32, max_distance: i32) {
        let chunk_size = self.config.chunk_size as i32;
        let cx = (center_x / chunk_size as f32).floor() as i32;
        let cz = (center_z / chunk_size as f32).floor() as i32;

        self.chunks.retain(|(x, z), _| {
            let dx = (x - cx).abs();
            let dz = (z - cz).abs();
            dx <= max_distance && dz <= max_distance
        });
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn config(&self) -> &TerrainConfig {
        &self.config
    }
}

// ─── Texture Splatting System ───────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TextureSplatLayer {
    pub layer: TerrainLayer,
    pub min_height: f32,
    pub max_height: f32,
    pub min_slope: f32,
    pub max_slope: f32,
    pub texture_scale: f32,
}

impl Default for TextureSplatLayer {
    fn default() -> Self {
        Self {
            layer: TerrainLayer::Grass,
            min_height: 0.3,
            max_height: 0.6,
            min_slope: 0.0,
            max_slope: 0.7,
            texture_scale: 1.0,
        }
    }
}

impl TextureSplatLayer {
    pub fn new(layer: TerrainLayer, min_h: f32, max_h: f32) -> Self {
        Self {
            layer,
            min_height: min_h,
            max_height: max_h,
            min_slope: 0.0,
            max_slope: 1.0,
            texture_scale: 1.0,
        }
    }

    pub fn with_slope(mut self, min_slope: f32, max_slope: f32) -> Self {
        self.min_slope = min_slope;
        self.max_slope = max_slope;
        self
    }

    pub fn weight(&self, normalized_height: f32, slope: f32) -> f32 {
        let h_in_range = (normalized_height - self.min_height)
            .clamp(0.0, self.max_height - self.min_height)
            / (self.max_height - self.min_height);
        let s_in_range = (slope - self.min_slope).clamp(0.0, self.max_slope - self.min_slope)
            / (self.max_slope - self.min_slope);

        (h_in_range * (1.0 - s_in_range)).sqrt()
    }
}

pub struct TextureSplatMap {
    layers: Vec<TextureSplatLayer>,
}

impl Default for TextureSplatMap {
    fn default() -> Self {
        Self::new()
    }
}

impl TextureSplatMap {
    pub fn new() -> Self {
        Self {
            layers: vec![
                TextureSplatLayer::new(TerrainLayer::Water, 0.0, 0.15).with_slope(0.0, 0.2),
                TextureSplatLayer::new(TerrainLayer::Sand, 0.1, 0.2).with_slope(0.0, 0.3),
                TextureSplatLayer::new(TerrainLayer::Grass, 0.15, 0.5),
                TextureSplatLayer::new(TerrainLayer::Dirt, 0.35, 0.6).with_slope(0.3, 0.6),
                TextureSplatLayer::new(TerrainLayer::Rock, 0.5, 0.85).with_slope(0.4, 1.0),
                TextureSplatLayer::new(TerrainLayer::Snow, 0.75, 1.0).with_slope(0.0, 0.5),
            ],
        }
    }

    pub fn get_weights(&self, normalized_height: f32, slope: f32) -> Vec<(TerrainLayer, f32)> {
        let weights: Vec<f32> = self
            .layers
            .iter()
            .map(|l| l.weight(normalized_height, slope))
            .collect();

        let total: f32 = weights.iter().sum();
        if total > 0.0 {
            self.layers
                .iter()
                .zip(weights.iter())
                .map(|(l, &w)| (l.layer, w / total))
                .collect()
        } else {
            self.layers.iter().map(|l| (l.layer, 0.0)).collect()
        }
    }

    pub fn dominant_layer(&self, normalized_height: f32, slope: f32) -> TerrainLayer {
        let mut max_weight = 0.0;
        let mut dominant = TerrainLayer::Grass;

        for (layer, weight) in self.get_weights(normalized_height, slope) {
            if weight > max_weight {
                max_weight = weight;
                dominant = layer;
            }
        }

        dominant
    }
}

// ─── Level of Detail System ────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LodLevel {
    L0, // Highest detail (64x64)
    L1, // Medium (32x32)
    L2, // Low (16x16)
    L3, // Lowest (8x8)
}

impl LodLevel {
    pub fn resolution(&self) -> usize {
        match self {
            LodLevel::L0 => 65,
            LodLevel::L1 => 33,
            LodLevel::L2 => 17,
            LodLevel::L3 => 9,
        }
    }

    pub fn chunk_size(&self) -> usize {
        match self {
            LodLevel::L0 => 64,
            LodLevel::L1 => 32,
            LodLevel::L2 => 16,
            LodLevel::L3 => 8,
        }
    }

    pub fn distance_threshold(&self) -> f32 {
        match self {
            LodLevel::L0 => 0.0,
            LodLevel::L1 => 100.0,
            LodLevel::L2 => 200.0,
            LodLevel::L3 => 400.0,
        }
    }

    pub fn from_distance(dist: f32) -> Self {
        if dist < LodLevel::L1.distance_threshold() {
            LodLevel::L0
        } else if dist < LodLevel::L2.distance_threshold() {
            LodLevel::L1
        } else if dist < LodLevel::L3.distance_threshold() {
            LodLevel::L2
        } else {
            LodLevel::L3
        }
    }
}

pub struct TerrainLodManager {
    lod_levels: [usize; 4],
    camera_position: Vec3,
}

impl Default for TerrainLodManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TerrainLodManager {
    pub fn new() -> Self {
        Self {
            lod_levels: [0, 0, 0, 0],
            camera_position: Vec3::ZERO,
        }
    }

    pub fn update_camera(&mut self, position: Vec3) {
        self.camera_position = position;
    }

    pub fn get_lod_for_chunk(&self, chunk_x: i32, chunk_z: i32, chunk_size: usize) -> LodLevel {
        let world_x = chunk_x as f32 * chunk_size as f32 + chunk_size as f32 / 2.0;
        let world_z = chunk_z as f32 * chunk_size as f32 + chunk_size as f32 / 2.0;

        let dx = world_x - self.camera_position.x;
        let dz = world_z - self.camera_position.z;
        let distance = (dx * dx + dz * dz).sqrt();

        LodLevel::from_distance(distance)
    }

    pub fn lod_counts(&self) -> &[usize; 4] {
        &self.lod_levels
    }

    pub fn increment_lod_count(&mut self, lod: LodLevel) {
        match lod {
            LodLevel::L0 => self.lod_levels[0] += 1,
            LodLevel::L1 => self.lod_levels[1] += 1,
            LodLevel::L2 => self.lod_levels[2] += 1,
            LodLevel::L3 => self.lod_levels[3] += 1,
        }
    }

    pub fn total_chunks(&self) -> usize {
        self.lod_levels.iter().sum()
    }
}

// ─── Terrain Collision ─────────────────────────────────────────────────────────

pub struct TerrainCollider {
    heightfield: Vec<f32>,
    width: usize,
    height: usize,
    scale: f32,
}

impl TerrainCollider {
    pub fn from_chunk(chunk: &TerrainChunk, scale: f32) -> Self {
        let width = (chunk.vertices.len() as f32).sqrt() as usize;
        let height = width;

        Self {
            heightfield: chunk.height_data.clone(),
            width,
            height,
            scale,
        }
    }

    pub fn sample_height(&self, local_x: f32, local_z: f32) -> f32 {
        let grid_x = (local_x / self.scale).clamp(0.0, (self.width - 1) as f32);
        let grid_z = (local_z / self.scale).clamp(0.0, (self.height - 1) as f32);

        let x0 = grid_x.floor() as usize;
        let z0 = grid_z.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let z1 = (z0 + 1).min(self.height - 1);

        let fx = grid_x.fract();
        let fz = grid_z.fract();

        let idx00 = z0 * self.width + x0;
        let idx10 = z0 * self.width + x1;
        let idx01 = z1 * self.width + x0;
        let idx11 = z1 * self.width + x1;

        let h00 = self.heightfield.get(idx00).copied().unwrap_or(0.0);
        let h10 = self.heightfield.get(idx10).copied().unwrap_or(0.0);
        let h01 = self.heightfield.get(idx01).copied().unwrap_or(0.0);
        let h11 = self.heightfield.get(idx11).copied().unwrap_or(0.0);

        let h0 = h00 * (1.0 - fx) + h10 * fx;
        let h1 = h01 * (1.0 - fx) + h11 * fx;

        h0 * (1.0 - fz) + h1 * fz
    }

    pub fn is_below_terrain(&self, x: f32, y: f32, z: f32) -> bool {
        let terrain_y = self.sample_height(x, z);
        y < terrain_y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terrain_config_default() {
        let config = TerrainConfig::default();
        assert_eq!(config.chunk_size, 64);
        assert_eq!(config.height_scale, 50.0);
    }

    #[test]
    fn test_lod_level_from_distance() {
        assert_eq!(LodLevel::from_distance(50.0), LodLevel::L0);
        assert_eq!(LodLevel::from_distance(150.0), LodLevel::L1);
        assert_eq!(LodLevel::from_distance(300.0), LodLevel::L2);
        assert_eq!(LodLevel::from_distance(500.0), LodLevel::L3);
    }

    #[test]
    fn test_splat_weights() {
        let splat = TextureSplatMap::new();
        let weights = splat.get_weights(0.3, 0.3);
        assert!(!weights.is_empty());
        let total: f32 = weights.iter().map(|(_, w)| w).sum();
        assert!((total - 1.0).abs() < 0.001);
    }
}
