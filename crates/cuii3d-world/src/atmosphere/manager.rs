//! Atmospheric Particle Manager — Unified atmospheric effects.

use crate::atmosphere::{
    AtmosphericParticles, FireflyBioluminescence, ParticleEmitter, ParticleType,
    SeasonalParticleSystem, Season, LeafParticle, PollenGrain,
};
use crate::biome::BiomeType;
use crate::wind::WindSystem;
use glam::{Vec3, Vec4};
use std::collections::HashMap;

pub struct AtmosphereParticleManager {
    pub dust: AtmosphericParticles,
    pub snow: AtmosphericParticles,
    pub rain: AtmosphericParticles,
    pub fireflies: FireflyBioluminescence,
    pub seasonal: SeasonalParticleSystem,
    pub dust_emitters: ParticleEmitter,
    pub ambient_light: f32,
    pub camera_pos: Vec3,
    pub time: f32,
    pub biome_particle_overrides: HashMap<BiomeType, ParticleOverride>,
}

#[derive(Debug, Clone)]
pub struct ParticleOverride {
    pub dust_density: f32,
    pub pollen_density: f32,
    pub firefly_density: f32,
    pub base_color: Vec4,
}

impl AtmosphereParticleManager {
    pub fn new() -> Self {
        let dust = AtmosphericParticles::new(ParticleType::Dust)
            .with_density(0.5)
            .with_wind_influence(0.8)
            .with_color(Vec4::new(0.8, 0.7, 0.5, 0.3))
            .with_spawn_area(Vec3::new(100.0, 30.0, 100.0));

        let snow = AtmosphericParticles::new(ParticleType::Snow)
            .with_density(0.0)
            .with_wind_influence(0.6)
            .with_color(Vec4::new(1.0, 1.0, 1.0, 0.8))
            .with_spawn_area(Vec3::new(150.0, 60.0, 150.0));

        let rain = AtmosphericParticles::new(ParticleType::Rain)
            .with_density(0.0)
            .with_wind_influence(0.2)
            .with_color(Vec4::new(0.6, 0.7, 0.9, 0.7))
            .with_spawn_area(Vec3::new(200.0, 100.0, 200.0));

        let mut biome_overrides = HashMap::new();
        biome_overrides.insert(
            BiomeType::Desert,
            ParticleOverride {
                dust_density: 2.0,
                pollen_density: 0.0,
                firefly_density: 0.0,
                base_color: Vec4::new(0.9, 0.7, 0.4, 0.4),
            },
        );
        biome_overrides.insert(
            BiomeType::Forest,
            ParticleOverride {
                dust_density: 0.3,
                pollen_density: 1.5,
                firefly_density: 1.0,
                base_color: Vec4::new(0.3, 0.6, 0.3, 0.4),
            },
        );
        biome_overrides.insert(
            BiomeType::Swamp,
            ParticleOverride {
                dust_density: 0.2,
                pollen_density: 0.5,
                firefly_density: 2.0,
                base_color: Vec4::new(0.2, 0.5, 0.4, 0.3),
            },
        );
        biome_overrides.insert(
            BiomeType::Grassland,
            ParticleOverride {
                dust_density: 0.5,
                pollen_density: 1.0,
                firefly_density: 0.5,
                base_color: Vec4::new(0.7, 0.8, 0.5, 0.3),
            },
        );
        biome_overrides.insert(
            BiomeType::Tundra,
            ParticleOverride {
                dust_density: 0.1,
                pollen_density: 0.0,
                firefly_density: 0.1,
                base_color: Vec4::new(0.9, 0.9, 0.95, 0.3),
            },
        );

        Self {
            dust,
            snow,
            rain,
            fireflies: FireflyBioluminescence::new(),
            seasonal: SeasonalParticleSystem::new(),
            ambient_light: 1.0,
            camera_pos: Vec3::ZERO,
            time: 0.0,
            biome_particle_overrides: biome_overrides,
            dust_emitters: ParticleEmitter::new(),
        }
    }

    pub fn add_dust_emitter(&mut self, position: Vec3, intensity: f32) {
        self.dust_emitters
            .push_emitter(position, intensity, ParticleType::Dust);
    }

    pub fn get_dust_emitters(&self) -> &ParticleEmitter {
        &self.dust_emitters
    }

    pub fn get_dust_emitters_mut(&mut self) -> &mut ParticleEmitter {
        &mut self.dust_emitters
    }

    pub fn update(
        &mut self,
        dt: f32,
        wind: &WindSystem,
        ambient_light: f32,
        temperature: f32,
        humidity: f32,
        is_raining: bool,
        is_snowing: bool,
        biome: BiomeType,
        camera_pos: Vec3,
    ) {
        self.time += dt;
        self.ambient_light = ambient_light;
        self.camera_pos = camera_pos;

        let wind_vec = wind.get_wind_at(camera_pos);

        self.dust.update(dt, wind_vec, camera_pos);
        self.snow.update(dt, wind_vec, camera_pos);
        self.rain.update(dt, wind_vec, camera_pos);

        self.fireflies.update(dt, ambient_light);
        self.seasonal.update(dt, wind_vec, camera_pos);
        self.seasonal.set_temperature(temperature);
        self.seasonal.set_humidity(humidity);

        if let Some(override_) = self.biome_particle_overrides.get(&biome).cloned() {
            self.apply_biome_override(&override_);
        }

        if is_raining && !is_snowing {
            self.rain.set_density(1.0);
            self.snow.set_density(0.0);
        } else if is_snowing {
            self.snow.set_density(1.0);
            self.rain.set_density(0.0);
        } else {
            self.rain.set_density(0.0);
            self.snow.set_density(0.0);
        }
    }

    fn apply_biome_override(&mut self, override_: &ParticleOverride) {
        self.dust.set_density(override_.dust_density);
    }

    pub fn set_rain_intensity(&mut self, intensity: f32) {
        self.rain.set_density(intensity.clamp(0.0, 1.0));
    }

    pub fn set_snow_intensity(&mut self, intensity: f32) {
        self.snow.set_density(intensity.clamp(0.0, 1.0));
    }

    pub fn set_season(&mut self, season: Season) {
        self.seasonal.set_season(season);
    }

    pub fn get_firefly_glow(&self, swarm_index: usize, particle_position: Vec3) -> (Vec4, f32) {
        let offset = particle_position.x * 0.1 + particle_position.z * 0.07;
        let intensity = self.fireflies.glow_intensity(swarm_index, offset);
        let color = self.fireflies.glow_color(swarm_index);
        let glowing = color * intensity;
        (glowing, intensity)
    }

    pub fn total_particle_count(&self) -> usize {
        self.dust.particle_count()
            + self.snow.particle_count()
            + self.rain.particle_count()
            + self.seasonal.leaf_count()
            + self.seasonal.pollen_count()
    }

    pub fn dust_count(&self) -> usize {
        self.dust.particle_count()
    }

    pub fn snow_count(&self) -> usize {
        self.snow.particle_count()
    }

    pub fn rain_count(&self) -> usize {
        self.rain.particle_count()
    }

    pub fn leaf_count(&self) -> usize {
        self.seasonal.leaf_count()
    }

    pub fn pollen_count(&self) -> usize {
        self.seasonal.pollen_count()
    }

    pub fn firefly_spawn_rate(&self) -> f32 {
        self.fireflies.spawn_rate_multiplier()
    }

    pub fn is_night(&self) -> bool {
        self.ambient_light < 0.3
    }

    pub fn dust_particles(&self) -> &[crate::atmosphere::particles::Particle] {
        self.dust.get_particles()
    }

    pub fn snow_particles(&self) -> &[crate::atmosphere::particles::Particle] {
        self.snow.get_particles()
    }

    pub fn rain_particles(&self) -> &[crate::atmosphere::particles::Particle] {
        self.rain.get_particles()
    }

    pub fn leaves(&self) -> &std::collections::VecDeque<LeafParticle> {
        self.seasonal.get_leaves()
    }

    pub fn pollen(&self) -> &std::collections::VecDeque<PollenGrain> {
        self.seasonal.get_pollen()
    }
}

impl Default for AtmosphereParticleManager {
    fn default() -> Self {
        Self::new()
    }
}
