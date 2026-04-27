//! Hydration System — Water pool generation, moisture propagation, and isolated pool handling.
//!
//! This module provides:
//! - Water pool generation using Worley noise
//! - Moisture propagation from water sources to surrounding biomes
//! - Detection and handling of isolated water pools

use glam::Vec2;
use serde::{Deserialize, Serialize};
 
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]

pub struct WaterPool {
    pub position: Vec2,
    pub volume: f32,
    pub is_isolated: bool,
}

impl WaterPool {
    pub fn new(position: Vec2, volume: f32, min_pool_size: f32) -> Self {
        Self {
            position,
            volume,
            is_isolated: volume < min_pool_size,
        }
    }

    pub fn moisture_influence(&self, distance: f32, moisture_radius: f32) -> f32 {
        if distance > moisture_radius {
            return 0.0;
        }
        let t = 1.0 - (distance / moisture_radius);
        t * t * (3.0 - 2.0 * t)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HumidityField {
    pub data: Vec<f32>,
    pub resolution: usize,
    pub scale: f32,
}

impl HumidityField {
    pub fn new(resolution: usize, scale: f32) -> Self {
        let total = resolution * resolution;
        Self {
            data: vec![50.0; total],
            resolution,
            scale,
        }
    }

    pub fn get_index(&self, x: usize, y: usize) -> usize {
        y * self.resolution + x
    }

    pub fn get(&self, x: usize, y: usize) -> f32 {
        let idx = self.get_index(x, y);
        self.data.get(idx).copied().unwrap_or(50.0)
    }

    pub fn set(&mut self, x: usize, y: usize, value: f32) {
        let idx = self.get_index(x, y);
        if idx < self.data.len() {
            self.data[idx] = value.clamp(0.0, 100.0);
        }
    }

    pub fn apply_moisture(&mut self, position: Vec2, amount: f32, cell_size: f32, moisture_radius: f32) {
        let cx = (position.x / cell_size).floor() as isize;
        let cy = (position.y / cell_size).floor() as isize;
        let radius_cells = (moisture_radius / cell_size).ceil() as isize;

        for dy in -radius_cells..=radius_cells {
            for dx in -radius_cells..=radius_cells {
                let px = cx + dx;
                let py = cy + dy;
                if px >= 0 && py >= 0 {
                    let dist_x = dx as f32 * cell_size;
                    let dist_y = dy as f32 * cell_size;
                    let dist = (dist_x * dist_x + dist_y * dist_y).sqrt();
                    let influence = amount * Self::smooth_step(0.0, moisture_radius, dist);
                    let idx = self.get_index(px as usize, py as usize);
                    if idx < self.data.len() {
                        self.data[idx] = (self.data[idx] + influence).clamp(0.0, 100.0);
                    }
                }
            }
        }
    }

    fn smooth_step(edge0: f32, edge1: f32, x: f32) -> f32 {
        let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    pub fn apply_evaporation(&mut self, dt: f32, evaporation_rate: f32) {
        for value in &mut self.data {
            *value = (*value - *value * evaporation_rate * dt).max(0.0);
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HydrationSystem {
    pub config: crate::config::WorldConfig,
    pub pools: Vec<WaterPool>,
    pub humidity_field: HumidityField,
    pub world_scale: f32,
}

impl HydrationSystem {
    pub fn new(resolution: usize, world_scale: f32) -> Self {
        Self {
            config: crate::config::WorldConfig::default(),
            pools: Vec::new(),
            humidity_field: HumidityField::new(resolution, world_scale),
            world_scale,
        }
    }

    pub fn generate_water_map(&mut self, worley: &super::biome_generator::WorleyNoise, viewport_width: f32, viewport_height: f32) {
        let cell_size = 16.0;
        let cells_x = (viewport_width / cell_size).ceil() as usize;
        let cells_y = (viewport_height / cell_size).ceil() as usize;

        self.pools.clear();
        self.pools.reserve(cells_x * cells_y / 16);

        let mut visited: Vec<Vec2> = Vec::new();

        for gy in 0..cells_y {
            for gx in 0..cells_x {
                let wx = gx as f32 * cell_size;
                let wy = gy as f32 * cell_size;

                let worley_val = worley.sample(wx, wy);

                if worley_val < 0.15 {
                    let pos = Vec2::new(wx, wy);
                    let mut is_visited = false;
                    for vp in &visited {
                        if vp.distance(pos) < cell_size {
                            is_visited = true;
                            break;
                        }
                    }
                        if !is_visited {
                            visited.push(pos);
                            let volume = (1.0 - worley_val / 0.15) * 100.0;
                            self.pools.push(WaterPool::new(pos, volume, self.config.min_pool_size));
                        }

                }
            }
        }

        self.propagate_moisture(cell_size);
    }

    fn propagate_moisture(&mut self, cell_size: f32) {
        for pool in &self.pools {
            self.humidity_field
                .apply_moisture(pool.position, pool.volume * 0.1, cell_size, self.config.moisture_radius);
        }
    }

    pub fn detect_isolated_pools(&mut self) {
        let n = self.pools.len();
        for i in 0..n {
            let mut connections = 0;
            for j in 0..n {
                if i != j {
                    let dist = self.pools[i].position.distance(self.pools[j].position);
                    if dist < self.config.moisture_radius * 2.0 {
                        connections += 1;
                    }
                }
            }
            self.pools[i].is_isolated = connections == 0;
        }
    }

    pub fn merge_small_pools(&mut self) {
        let mut to_remove: Vec<usize> = Vec::new();

        for i in 0..self.pools.len() {
            if self.pools[i].volume < self.config.min_pool_size && !self.pools[i].is_isolated {
                for j in 0..self.pools.len() {
                    if i != j && self.pools[j].volume >= self.config.min_pool_size {
                        let dist = self.pools[i].position.distance(self.pools[j].position);
                        if dist < self.config.merge_threshold {
                            self.pools[j].volume += self.pools[i].volume;
                            to_remove.push(i);
                            break;
                        }
                    }
                }
            }
        }

        to_remove.sort_unstable();
        to_remove.dedup();
        for idx in to_remove.iter().rev() {
            self.pools.remove(*idx);
        }
    }

    pub fn smooth_boundaries(&mut self, radius: f32) {
        let resolution = self.humidity_field.resolution;
        let cell_size = self.world_scale / resolution as f32;
        let radius_cells = (radius / cell_size).ceil() as isize;

        let mut smoothed = self.humidity_field.data.clone();

        for py in radius_cells as usize..(resolution - radius_cells as usize) {
            for px in radius_cells as usize..(resolution - radius_cells as usize) {
                let mut sum = 0.0;
                let mut count = 0isize;

                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let nx = px as isize + dx;
                        let ny = py as isize + dy;
                        if nx >= 0 && ny >= 0 {
                            let idx = self.humidity_field.get_index(nx as usize, ny as usize);
                            if idx < self.humidity_field.data.len() {
                                sum += self.humidity_field.data[idx];
                                count += 1;
                            }
                        }
                    }
                }

                if count > 0 {
                    let idx = self.humidity_field.get_index(px, py);
                    smoothed[idx] = sum / count as f32;
                }
            }
        }

        self.humidity_field.data = smoothed;
    }

    pub fn humidity_at(&self, position: Vec2) -> f32 {
        let cell_size = self.world_scale / self.humidity_field.resolution as f32;
        let cx = (position.x / cell_size).floor() as isize;
        let cy = (position.y / cell_size).floor() as isize;

        if cx >= 0 && cy >= 0 {
            self.humidity_field.get(cx as usize, cy as usize)
        } else {
            50.0
        }
    }

    pub fn update(&mut self, dt: f32, precipitation: f32) {
        if precipitation > 0.0 {
            for value in &mut self.humidity_field.data {
                *value = (*value + precipitation * dt * 20.0).clamp(0.0, 100.0);
            }
        }

        self.humidity_field.apply_evaporation(dt, self.config.evaporation_rate);
    }


    pub fn pool_count(&self) -> usize {
        self.pools.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_humidity_field_basic() {
        let mut field = HumidityField::new(64, 1024.0);
        field.set(10, 10, 80.0);
        assert!((field.get(10, 10) - 80.0).abs() < 0.001);
    }

    #[test]
    fn test_hydration_system_creation() {
        let system = HydrationSystem::new(64, 1024.0);
        assert_eq!(system.pool_count(), 0);
    }

    #[test]
    fn test_pool_moisture_influence() {
        let pool = WaterPool::new(Vec2::ZERO, 50.0, 1.0);
        assert!(pool.moisture_influence(0.0) > pool.moisture_influence(MOISTURE_RADIUS));
    }

    #[test]
    fn test_evaporation() {
        let mut field = HumidityField::new(32, 512.0);
        field.set(16, 16, 100.0);
        field.apply_evaporation(1.0);
        assert!(field.get(16, 16) < 100.0);
    }
}