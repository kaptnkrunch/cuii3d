//! Seasonal Particle Behavior — Leaves, pollen, temperature-based effects.

use glam::{Vec3, Vec4};
use std::collections::VecDeque;
use crate::noise::rng::rand_float;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Default for Season {
    fn default() -> Self {
        Season::Summer
    }
}

#[derive(Debug, Clone)]
pub struct LeafParticle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation_angle: f32,
    pub rotation_speed: f32,
    pub tumble_axis: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Vec4,
    pub season: Season,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LeafColor {
    Green,
    Yellow,
    Orange,
    Red,
    Brown,
}

impl LeafColor {
    pub fn to_vec4(&self) -> Vec4 {
        match self {
            LeafColor::Green => Vec4::new(0.3, 0.7, 0.2, 0.9),
            LeafColor::Yellow => Vec4::new(0.9, 0.8, 0.1, 0.9),
            LeafColor::Orange => Vec4::new(0.9, 0.5, 0.1, 0.9),
            LeafColor::Red => Vec4::new(0.8, 0.2, 0.1, 0.9),
            LeafColor::Brown => Vec4::new(0.5, 0.3, 0.1, 0.8),
        }
    }
}

pub struct SeasonalParticleSystem {
    season: Season,
    temperature: f32,
    humidity: f32,
    falling_leaves: VecDeque<LeafParticle>,
    pollen_particles: VecDeque<PollenGrain>,
    max_leaves: usize,
    max_pollen: usize,
    leaf_spawn_timer: f32,
    pollen_spawn_timer: f32,
    time: f32,
    autumn_colors: Vec<LeafColor>,
}

#[derive(Debug, Clone)]
pub struct PollenGrain {
    pub position: Vec3,
    pub velocity: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Vec4,
    pub buoyancy: f32,
}

impl SeasonalParticleSystem {
    pub fn new() -> Self {
        Self {
            season: Season::Summer,
            temperature: 20.0,
            humidity: 0.5,
            falling_leaves: VecDeque::with_capacity(500),
            pollen_particles: VecDeque::with_capacity(1000),
            max_leaves: 500,
            max_pollen: 1000,
            leaf_spawn_timer: 0.0,
            pollen_spawn_timer: 0.0,
            time: 0.0,
            autumn_colors: vec![
                LeafColor::Yellow,
                LeafColor::Orange,
                LeafColor::Red,
                LeafColor::Brown,
            ],
        }
    }

    pub fn set_season(&mut self, season: Season) {
        self.season = season;
    }

    pub fn set_temperature(&mut self, temp: f32) {
        self.temperature = temp;
    }

    pub fn set_humidity(&mut self, humidity: f32) {
        self.humidity = humidity.clamp(0.0, 1.0);
    }

    pub fn update(&mut self, dt: f32, wind: Vec3, camera_pos: Vec3) {
        self.time += dt;

        self.update_leaves(dt, wind, camera_pos);
        self.update_pollen(dt, wind, camera_pos);

        if self.season == Season::Spring || self.season == Season::Summer {
            self.spawn_pollen(dt, camera_pos);
        }

        if self.season == Season::Autumn {
            self.spawn_autumn_leaves(dt, camera_pos);
        }
    }

    fn update_leaves(&mut self, dt: f32, wind: Vec3, camera_pos: Vec3) {
        for leaf in &mut self.falling_leaves {
            let wind_force = wind * (0.5 + self.humidity * 0.3);
            leaf.velocity += wind_force * dt;
            leaf.velocity.y -= 1.5 * dt;

            leaf.velocity *= 0.97;

            leaf.position += leaf.velocity * dt;

            leaf.rotation_angle += leaf.rotation_speed * dt;

            leaf.life -= dt;
        }

        self.falling_leaves
            .retain(|l| l.life > 0.0 && l.position.y > -5.0);

        let max_dist = 120.0;
        self.falling_leaves
            .retain(|l| l.position.distance(camera_pos) < max_dist);
    }

    fn update_pollen(&mut self, dt: f32, wind: Vec3, camera_pos: Vec3) {
        for pollen in &mut self.pollen_particles {
            let buoyancy = pollen.buoyancy * 0.5;
            pollen.velocity.y += buoyancy * dt;

            pollen.velocity += wind * dt * 0.3;
            pollen.velocity *= 0.98;

            pollen.position += pollen.velocity * dt;
            pollen.life -= dt;
        }

        self.pollen_particles.retain(|p| p.life > 0.0);

        let max_dist = 100.0;
        self.pollen_particles
            .retain(|p| p.position.distance(camera_pos) < max_dist);
    }

    fn spawn_autumn_leaves(&mut self, dt: f32, camera_pos: Vec3) {
        self.leaf_spawn_timer += dt;

        let spawn_interval = 0.3;
        while self.leaf_spawn_timer >= spawn_interval && self.falling_leaves.len() < self.max_leaves
        {
            self.leaf_spawn_timer -= spawn_interval;

            let offset = Vec3::new(
                (rand_float() - 0.5) * 80.0,
                40.0,
                (rand_float() - 0.5) * 80.0,
            );

            let color_idx = (rand_float() * self.autumn_colors.len() as f32) as usize
                % self.autumn_colors.len();

            self.falling_leaves.push_back(LeafParticle {
                position: camera_pos + offset,
                velocity: Vec3::new((rand_float() - 0.5) * 2.0, -0.5, (rand_float() - 0.5) * 2.0),
                rotation_angle: rand_float() * std::f32::consts::TAU,
                rotation_speed: (rand_float() - 0.5) * 3.0,
                tumble_axis: Vec3::new(rand_float() - 0.5, 0.0, rand_float() - 0.5).normalize(),
                life: rand_float() * 15.0 + 10.0,
                max_life: 25.0,
                size: rand_float() * 0.3 + 0.15,
                color: self.autumn_colors[color_idx].to_vec4(),
                season: Season::Autumn,
            });
        }
    }

    fn spawn_pollen(&mut self, dt: f32, camera_pos: Vec3) {
        self.pollen_spawn_timer += dt;

        let spawn_interval = 0.05;
        while self.pollen_spawn_timer >= spawn_interval
            && self.pollen_particles.len() < self.max_pollen
        {
            self.pollen_spawn_timer -= spawn_interval;

            let temp_factor = if self.temperature > 15.0 && self.temperature < 30.0 {
                1.0
            } else {
                0.3
            };

            if rand_float() > temp_factor {
                continue;
            }

            let spawn_offset = Vec3::new(
                (rand_float() - 0.5) * 60.0,
                5.0 + rand_float() * 20.0,
                (rand_float() - 0.5) * 60.0,
            );

            self.pollen_particles.push_back(PollenGrain {
                position: camera_pos + spawn_offset,
                velocity: Vec3::new(
                    (rand_float() - 0.5) * 1.0,
                    rand_float() * 0.5,
                    (rand_float() - 0.5) * 1.0,
                ),
                life: rand_float() * 20.0 + 10.0,
                max_life: 30.0,
                size: rand_float() * 0.02 + 0.01,
                color: Vec4::new(0.9, 0.85, 0.4, 0.6),
                buoyancy: rand_float() * 0.3 + 0.1,
            });
        }
    }

    pub fn leaf_count(&self) -> usize {
        self.falling_leaves.len()
    }

    pub fn pollen_count(&self) -> usize {
        self.pollen_particles.len()
    }

    pub fn get_leaves(&self) -> &VecDeque<LeafParticle> {
        &self.falling_leaves
    }

    pub fn get_pollen(&self) -> &VecDeque<PollenGrain> {
        &self.pollen_particles
    }

    pub fn season(&self) -> Season {
        self.season
    }
}

impl Default for SeasonalParticleSystem {
    fn default() -> Self {
        Self::new()
    }
}
