//! Biome Map — Procedural biome assignment and blending.

use super::Biome;
use std::collections::HashMap;

pub struct BiomeMap {
    width: u32,
    height: u32,
    biomes: Vec<Biome>,
    biome_indices: Vec<u32>,
    blend_cache: HashMap<(u32, u32), Vec<BiomeBlend>>,
}

#[derive(Debug, Clone)]
pub struct BiomeBlend {
    pub biome_index: u32,
    pub weight: f32,
}

impl BiomeMap {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            biomes: Vec::new(),
            biome_indices: vec![0; size],
            blend_cache: HashMap::new(),
        }
    }

    pub fn add_biome(&mut self, biome: Biome) -> u32 {
        let index = self.biomes.len() as u32;
        self.biomes.push(biome);
        index
    }

    pub fn generate(
        &mut self,
        temperature_map: &[f32],
        humidity_map: &[f32],
        altitude_map: &[f32],
    ) {
        let size = (self.width * self.height) as usize;

        for i in 0..size {
            let temp = temperature_map.get(i).copied().unwrap_or(20.0);
            let hum = humidity_map.get(i).copied().unwrap_or(50.0);
            let alt = altitude_map.get(i).copied().unwrap_or(0.0);

            let mut best_biome = 0;
            let mut best_factor = 0.0f32;

            for (idx, biome) in self.biomes.iter().enumerate() {
                let factor = biome.blend_factor(temp, hum, alt);
                if factor > best_factor {
                    best_factor = factor;
                    best_biome = idx as u32;
                }
            }

            self.biome_indices[i] = best_biome;
        }
    }

    pub fn get_biome_at(&self, x: u32, y: u32) -> Option<&Biome> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y * self.width + x) as usize;
        self.biome_indices
            .get(index)
            .and_then(|&idx| self.biomes.get(idx as usize))
    }

    pub fn get_blended_biomes(&mut self, x: u32, y: u32, radius: u32) -> Vec<BiomeBlend> {
        let cache_key = (x, y);
        if let Some(cached) = self.blend_cache.get(&cache_key) {
            return cached.clone();
        }

        let mut blends: HashMap<u32, f32> = HashMap::new();
        let r = radius as i32;
        let cx = x as i32;
        let cy = y as i32;

        for dy in -r..=r {
            for dx in -r..=r {
                let nx = cx + dx;
                let ny = cy + dy;

                if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                    continue;
                }

                let dist = ((dx * dx + dy * dy) as f32).sqrt();
                if dist > r as f32 {
                    continue;
                }

                let falloff = 1.0 - (dist / r as f32);
                let index = ((ny as u32) * self.width + (nx as u32)) as usize;

                if let Some(&biome_idx) = self.biome_indices.get(index) {
                    *blends.entry(biome_idx).or_insert(0.0) += falloff;
                }
            }
        }

        let total: f32 = blends.values().sum();
        let result: Vec<BiomeBlend> = blends
            .into_iter()
            .map(|(idx, weight)| BiomeBlend {
                biome_index: idx,
                weight: weight / total,
            })
            .collect();

        self.blend_cache.insert(cache_key, result.clone());
        result
    }

    pub fn get_foliage_density_at(&self, x: u32, y: u32) -> f32 {
        self.get_biome_at(x, y)
            .map(|b| b.foliage_density)
            .unwrap_or(1.0)
    }

    pub fn get_weather_at(&self, x: u32, y: u32) -> super::WeatherState {
        self.get_biome_at(x, y)
            .map(|b| b.weather)
            .unwrap_or_default()
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn biome_count(&self) -> usize {
        self.biomes.len()
    }
}

pub struct BiomeBlending;

impl BiomeBlending {
    pub fn linear_blend(biome_a: &Biome, biome_b: &Biome, t: f32) -> Biome {
        let t = t.clamp(0.0, 1.0);
        let one_minus_t = 1.0 - t;

        let color_a = biome_a.color_tint;
        let color_b = biome_b.color_tint;
        let blended_color = color_a * one_minus_t + color_b * t;

        let temp_a = biome_a.temperature_range;
        let temp_b = biome_b.temperature_range;
        let blended_temp = (
            temp_a.0 * one_minus_t + temp_b.0 * t,
            temp_a.1 * one_minus_t + temp_b.1 * t,
        );

        let hum_a = biome_a.humidity_range;
        let hum_b = biome_b.humidity_range;
        let blended_hum = (
            hum_a.0 * one_minus_t + hum_b.0 * t,
            hum_a.1 * one_minus_t + hum_b.1 * t,
        );

        let mut blended = Biome::new(
            biome_a.biome_type.clone(),
            &format!("{}_{}_blend", biome_a.name, biome_b.name),
        );
        blended.color_tint = blended_color;
        blended.temperature_range = blended_temp;
        blended.humidity_range = blended_hum;
        blended.foliage_density =
            biome_a.foliage_density * one_minus_t + biome_b.foliage_density * t;

        blended
    }

    pub fn smoothstep_blend(a: f32, b: f32, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t) * (b - a) + a
    }

    pub fn smooth_blend_biomes(biome_a: &Biome, biome_b: &Biome, t: f32) -> Biome {
        let smooth_t = Self::smoothstep_blend(0.0, 1.0, t);
        Self::linear_blend(biome_a, biome_b, smooth_t)
    }
}
