//! Atmospheric Particles — Pollen, dust, leaves, snow, rain.

use glam::{Vec3, Vec4};
use crate::noise::rng::rand_float;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleType {
    Pollen,
    Dust,
    FallingLeaves,
    Snow,
    Rain,
    Fireflies,
    Ash,
    Sparks,
}

pub struct AtmosphericParticles {
    particles: Vec<Particle>,
    max_particles: usize,
    particle_type: ParticleType,
    density: f32,
    drift_speed: Vec3,
    wind_influence: f32,
    color: Vec4,
    spawn_area: Vec3,
}

#[derive(Debug, Clone)]
pub struct Particle {
    position: Vec3,
    velocity: Vec3,
    life: f32,
    _max_life: f32,
    _size: f32,
    _color: Vec4,
}

impl AtmosphericParticles {
    pub fn new(particle_type: ParticleType) -> Self {
        Self {
            particles: Vec::new(),
            max_particles: 10000,
            particle_type,
            density: 1.0,
            drift_speed: Vec3::ZERO,
            wind_influence: 0.5,
            color: Vec4::ONE,
            spawn_area: Vec3::new(100.0, 50.0, 100.0),
        }
    }

    pub fn with_density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    pub fn set_density(&mut self, density: f32) {
        self.density = density;
    }

    pub fn with_drift(mut self, drift: Vec3) -> Self {
        self.drift_speed = drift;
        self
    }

    pub fn with_wind_influence(mut self, influence: f32) -> Self {
        self.wind_influence = influence.clamp(0.0, 1.0);
        self
    }

    pub fn with_color(mut self, color: Vec4) -> Self {
        self.color = color;
        self
    }

    pub fn with_spawn_area(mut self, area: Vec3) -> Self {
        self.spawn_area = area;
        self
    }

    pub fn update(&mut self, dt: f32, wind: Vec3, camera_pos: Vec3) {
        self.spawn_particles(dt, camera_pos);

        for particle in &mut self.particles {
            let wind_force = wind * self.wind_influence;
            particle.velocity += (self.drift_speed + wind_force) * dt;
            particle.velocity *= 0.98;
            particle.position += particle.velocity * dt;
            particle.life -= dt;
        }

        self.particles.retain(|p| p.life > 0.0);
        self.remove_distant_particles(camera_pos);
    }

    fn spawn_particles(&mut self, dt: f32, camera_pos: Vec3) {
        let spawn_rate = (self.density * 100.0) as i32;
        let spawn_count = ((spawn_rate as f32) * dt).ceil() as usize;

        for _ in 0..spawn_count.min(100) {
            if self.particles.len() >= self.max_particles {
                break;
            }

            let offset = Vec3::new(
                (rand_float() - 0.5) * self.spawn_area.x,
                (rand_float() - 0.5) * self.spawn_area.y,
                (rand_float() - 0.5) * self.spawn_area.z,
            );

            let position = camera_pos + offset;
            let velocity = self.get_initial_velocity();

            self.particles.push(Particle {
                position,
                velocity,
                life: rand_float() * 10.0 + 5.0,
                _max_life: 15.0,
                _size: self.get_particle_size(),
                _color: self.color,
            });
        }
    }

    fn get_initial_velocity(&self) -> Vec3 {
        match self.particle_type {
            ParticleType::Rain => Vec3::new(0.0, -20.0, 0.0),
            ParticleType::Snow => Vec3::new(0.0, -2.0, 0.0),
            ParticleType::Fireflies => Vec3::new(0.0, 1.0, 0.0),
            _ => self.drift_speed * 0.5,
        }
    }

    fn get_particle_size(&self) -> f32 {
        match self.particle_type {
            ParticleType::Dust => 0.1,
            ParticleType::Pollen => 0.05,
            ParticleType::FallingLeaves => 0.3,
            ParticleType::Snow => 0.2,
            ParticleType::Rain => 0.05,
            ParticleType::Fireflies => 0.1,
            ParticleType::Ash => 0.08,
            ParticleType::Sparks => 0.03,
        }
    }

    fn remove_distant_particles(&mut self, camera_pos: Vec3) {
        let max_dist = 150.0;
        self.particles
            .retain(|p| p.position.distance(camera_pos) < max_dist);
    }

    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    pub fn get_particles(&self) -> &[Particle] {
        &self.particles
    }
}

pub struct ParticleEmitter {
    emitters: Vec<Emitter>,
}

#[derive(Debug, Clone)]
struct Emitter {
    position: Vec3,
    emission_rate: f32,
    _particle_type: ParticleType,
    velocity: Vec3,
    spread: f32,
    lifetime_range: (f32, f32),
}

impl ParticleEmitter {
    pub fn new() -> Self {
        Self {
            emitters: Vec::new(),
        }
    }

    pub fn add_emitter(
        mut self,
        position: Vec3,
        emission_rate: f32,
        particle_type: ParticleType,
    ) -> Self {
        self.emitters.push(Emitter {
            position,
            emission_rate,
            _particle_type: particle_type,
            velocity: Vec3::ZERO,
            spread: 0.5,
            lifetime_range: (2.0, 5.0),
        });
        self
    }

    pub fn add_fire_emitter(&mut self, position: Vec3) {
        self.emitters.push(Emitter {
            position,
            emission_rate: 50.0,
            _particle_type: ParticleType::Sparks,
            velocity: Vec3::new(0.0, 5.0, 0.0),
            spread: 1.0,
            lifetime_range: (1.0, 3.0),
        });
    }

    pub fn add_ash_emitter(&mut self, position: Vec3) {
        self.emitters.push(Emitter {
            position,
            emission_rate: 30.0,
            _particle_type: ParticleType::Ash,
            velocity: Vec3::new(0.0, 2.0, 0.0),
            spread: 2.0,
            lifetime_range: (5.0, 15.0),
        });
    }

    pub fn push_emitter(
        &mut self,
        position: Vec3,
        emission_rate: f32,
        particle_type: ParticleType,
    ) {
        self.emitters.push(Emitter {
            position,
            emission_rate,
            _particle_type: particle_type,
            velocity: Vec3::ZERO,
            spread: 0.5,
            lifetime_range: (2.0, 5.0),
        });
    }

    pub fn emit(&mut self, dt: f32) -> Vec<Particle> {
        let mut emitted = Vec::new();

        for emitter in &self.emitters {
            let count = ((emitter.emission_rate * dt) as i32).max(1) as usize;

            for _ in 0..count.min(50) {
                let offset = Vec3::new(
                    (rand_float() - 0.5) * emitter.spread,
                    0.0,
                    (rand_float() - 0.5) * emitter.spread,
                );

                let position = emitter.position + offset;
                let velocity = emitter.velocity
                    + Vec3::new(
                        (rand_float() - 0.5) * emitter.spread,
                        rand_float() * 0.5,
                        (rand_float() - 0.5) * emitter.spread,
                    );

                let lifetime = emitter.lifetime_range.0
                    + rand_float() * (emitter.lifetime_range.1 - emitter.lifetime_range.0);

                emitted.push(Particle {
                    position,
                    velocity,
                    life: lifetime,
                    _max_life: lifetime,
                    _size: 0.1,
                    _color: Vec4::ONE,
                });
            }
        }

        emitted
    }

    pub fn emitter_count(&self) -> usize {
        self.emitters.len()
    }
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(123456789);
}

// Removed duplicate rand_float

