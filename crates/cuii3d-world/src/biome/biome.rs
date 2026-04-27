//! Biome definitions — Environment types with foliage and weather settings.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::material;

// Biome materials are handled in the biome/material.rs module
// The a priori assumption was a nested module, but it's a sibling.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiomeType {
    Forest,
    Grassland,
    Desert,
    Tundra,
    Swamp,
    Mountain,
    Coastal,
    Urban,
    Industrial,
}

impl BiomeType {
    pub fn display_name(&self) -> &'static str {
        match self {
            BiomeType::Forest => "Forest",
            BiomeType::Grassland => "Grassland",
            BiomeType::Desert => "Desert",
            BiomeType::Tundra => "Tundra",
            BiomeType::Swamp => "Swamp",
            BiomeType::Mountain => "Mountain",
            BiomeType::Coastal => "Coastal",
            BiomeType::Urban => "Urban",
            BiomeType::Industrial => "Industrial",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Biome {
    pub biome_type: BiomeType,
    pub name: String,
    pub primary_foliage: Vec<String>,
    pub secondary_foliage: Vec<String>,
    pub ground_cover: Vec<String>,
    pub weather: WeatherState,
    pub color_tint: Vec3,
    pub temperature_range: (f32, f32),
    pub humidity_range: (f32, f32),
    pub altitude_range: (f32, f32),
    pub foliage_density: f32,
    pub material: material::BiomeMaterial,
}

impl Biome {
    pub fn new(biome_type: BiomeType, name: &str) -> Self {
        Self {
            biome_type,
            name: name.to_string(),
            primary_foliage: Vec::new(),
            secondary_foliage: Vec::new(),
            ground_cover: Vec::new(),
            weather: WeatherState::Clear,
            color_tint: Vec3::ONE,
            temperature_range: (-20.0, 40.0),
            humidity_range: (0.0, 100.0),
            altitude_range: (0.0, 1000.0),
            foliage_density: 1.0,
            material: material::BiomeMaterial::default(),
        }
    }

    pub fn with_foliage(
        mut self,
        primary: Vec<&str>,
        secondary: Vec<&str>,
        ground: Vec<&str>,
    ) -> Self {
        self.primary_foliage = primary.into_iter().map(|s| s.to_string()).collect();
        self.secondary_foliage = secondary.into_iter().map(|s| s.to_string()).collect();
        self.ground_cover = ground.into_iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn with_weather(mut self, weather: WeatherState) -> Self {
        self.weather = weather;
        self
    }

    pub fn with_color_tint(mut self, tint: Vec3) -> Self {
        self.color_tint = tint;
        self
    }

    pub fn with_temperature_range(mut self, min: f32, max: f32) -> Self {
        self.temperature_range = (min, max);
        self
    }

    pub fn with_humidity_range(mut self, min: f32, max: f32) -> Self {
        self.humidity_range = (min, max);
        self
    }

    pub fn with_altitude_range(mut self, min: f32, max: f32) -> Self {
        self.altitude_range = (min, max);
        self
    }

    pub fn with_foliage_density(mut self, density: f32) -> Self {
        self.foliage_density = density.clamp(0.0, 2.0);
        self
    }

    pub fn with_material(mut self, material: material::BiomeMaterial) -> Self {
        self.material = material;
        self
    }

    pub fn matches_conditions(&self, temperature: f32, humidity: f32, altitude: f32) -> bool {
        let (temp_min, temp_max) = self.temperature_range;
        let (hum_min, hum_max) = self.humidity_range;
        let (alt_min, alt_max) = self.altitude_range;

        temperature >= temp_min
            && temperature <= temp_max
            && humidity >= hum_min
            && humidity <= hum_max
            && altitude >= alt_min
            && altitude <= alt_max
    }

    pub fn blend_factor(&self, temperature: f32, humidity: f32, altitude: f32) -> f32 {
        if !self.matches_conditions(temperature, humidity, altitude) {
            return 0.0;
        }

        let (temp_min, temp_max) = self.temperature_range;
        let (hum_min, hum_max) = self.humidity_range;
        let (alt_min, alt_max) = self.altitude_range;

        let temp_range = temp_max - temp_min;
        let hum_range = hum_max - hum_min;
        let alt_range = alt_max - alt_min;

        let temp_mid = (temp_min + temp_max) / 2.0;
        let hum_mid = (hum_min + hum_max) / 2.0;
        let alt_mid = (alt_min + alt_max) / 2.0;

        let temp_factor = if temp_range > 0.0 {
            1.0 - ((temperature - temp_mid).abs() / (temp_range / 2.0))
        } else {
            1.0
        };

        let hum_factor = if hum_range > 0.0 {
            1.0 - ((humidity - hum_mid).abs() / (hum_range / 2.0))
        } else {
            1.0
        };

        let alt_factor = if alt_range > 0.0 {
            1.0 - ((altitude - alt_mid).abs() / (alt_range / 2.0))
        } else {
            1.0
        };

        (temp_factor * hum_factor * alt_factor).clamp(0.0, 1.0)
    }

    /// Apply humidity-based morphing to this biome's material.
    pub fn apply_humidity_morph(&mut self, humidity: f32) {
        self.material.apply_humidity_morph(humidity);
    }
}

#[derive(Debug, Clone)]
pub struct BiomeRequirements {
    pub min_temperature: f32,
    pub max_temperature: f32,
    pub min_humidity: f32,
    pub max_humidity: f32,
    pub min_altitude: f32,
    pub max_altitude: f32,
    pub required_biomes: Vec<BiomeType>,
}

impl Default for BiomeRequirements {
    fn default() -> Self {
        Self {
            min_temperature: -20.0,
            max_temperature: 50.0,
            min_humidity: 0.0,
            max_humidity: 100.0,
            min_altitude: 0.0,
            max_altitude: 2000.0,
            required_biomes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeatherState {
    Clear,
    Cloudy,
    Rain { intensity: f32 },
    Storm { lightning: bool },
    Fog { density: f32 },
    Snow { accumulation: f32 },
}

impl Default for WeatherState {
    fn default() -> Self {
        WeatherState::Clear
    }
}

impl WeatherState {
    pub fn visibility_modifier(&self) -> f32 {
        match self {
            WeatherState::Clear => 1.0,
            WeatherState::Cloudy => 0.9,
            WeatherState::Rain { intensity } => 1.0 - intensity * 0.5,
            WeatherState::Storm { .. } => 0.3,
            WeatherState::Fog { density } => 1.0 - density,
            WeatherState::Snow { .. } => 0.5,
        }
    }

    pub fn movement_modifier(&self) -> f32 {
        match self {
            WeatherState::Clear => 1.0,
            WeatherState::Cloudy => 1.0,
            WeatherState::Rain { .. } => 0.8,
            WeatherState::Storm { .. } => 0.5,
            WeatherState::Fog { .. } => 0.95,
            WeatherState::Snow { accumulation } => 1.0 - accumulation * 0.7,
        }
    }

    pub fn ambient_light_modifier(&self, base_light: f32) -> f32 {
        match self {
            WeatherState::Clear => base_light,
            WeatherState::Cloudy => base_light * 0.7,
            WeatherState::Rain { .. } => base_light * 0.5,
            WeatherState::Storm { lightning: true } => base_light * 0.3,
            WeatherState::Storm { lightning: false } => base_light * 0.4,
            WeatherState::Fog { density } => base_light * (1.0 - density * 0.6),
            WeatherState::Snow { .. } => base_light * 0.8,
        }
    }
}

pub struct FactionBiomes;

impl FactionBiomes {
    pub fn stormguard() -> Vec<Biome> {
        vec![
            Biome::new(BiomeType::Industrial, "Industrial Zone")
                .with_foliage(
                    vec!["pipes", "tanks"],
                    vec!["crates", "wires"],
                    vec!["oil_puddles"],
                )
                .with_weather(WeatherState::Fog { density: 0.2 })
                .with_color_tint(Vec3::new(0.6, 0.5, 0.4))
                .with_temperature_range(-10.0, 35.0)
                .with_humidity_range(30.0, 80.0),
            Biome::new(BiomeType::Urban, "Urban Ruins")
                .with_foliage(
                    vec!["rubble", "dead_trees"],
                    vec!["vines", "cracks"],
                    vec!["dust"],
                )
                .with_weather(WeatherState::Cloudy)
                .with_color_tint(Vec3::new(0.5, 0.5, 0.55))
                .with_temperature_range(0.0, 30.0)
                .with_humidity_range(40.0, 70.0),
        ]
    }

    pub fn ironclad() -> Vec<Biome> {
        vec![
            Biome::new(BiomeType::Mountain, "Ironclad Highlands")
                .with_foliage(
                    vec!["iron_ore", "crystal"],
                    vec!["metal_sheeting", "wires"],
                    vec!["grit"],
                )
                .with_weather(WeatherState::Cloudy)
                .with_color_tint(Vec3::new(0.4, 0.45, 0.5))
                .with_temperature_range(-20.0, 20.0)
                .with_humidity_range(20.0, 60.0)
                .with_altitude_range(500.0, 2000.0),
            Biome::new(BiomeType::Industrial, "Foundry District")
                .with_foliage(vec!["furnace", "slag"], vec!["pipes", "gears"], vec!["ash"])
                .with_weather(WeatherState::Fog { density: 0.3 })
                .with_color_tint(Vec3::new(0.5, 0.3, 0.2))
                .with_temperature_range(20.0, 50.0)
                .with_humidity_range(10.0, 40.0),
        ]
    }

    pub fn shadowtech() -> Vec<Biome> {
        vec![
            Biome::new(BiomeType::Swamp, "Shadowtech Wetlands")
                .with_foliage(
                    vec!["bioluminescent_plants", "fungi"],
                    vec!["vines", "tendrils"],
                    vec!["mist"],
                )
                .with_weather(WeatherState::Fog { density: 0.4 })
                .with_color_tint(Vec3::new(0.2, 0.3, 0.4))
                .with_temperature_range(10.0, 25.0)
                .with_humidity_range(70.0, 100.0),
            Biome::new(BiomeType::Coastal, "Data Shore")
                .with_foliage(
                    vec!["fiber_optic_coral", "circuit_seaweed"],
                    vec!["holographic_kelp", "data_plants"],
                    vec!["sand"],
                )
                .with_weather(WeatherState::Rain { intensity: 0.3 })
                .with_color_tint(Vec3::new(0.3, 0.5, 0.6))
                .with_temperature_range(15.0, 28.0)
                .with_humidity_range(80.0, 100.0)
                .with_altitude_range(0.0, 50.0),
        ]
    }
}
