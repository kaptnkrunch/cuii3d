//! Wind System — Core wind simulation with gusts and turbulence.

use glam::{Vec2, Vec3};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct WindSystem {
    pub direction: Vec2,
    pub strength: f32,
    pub turbulence: f32,
    pub gusts: VecDeque<WindGust>,
    pub time: f32,
    pub gust_cooldown: f32,
}

#[derive(Debug, Clone)]
pub struct WindGust {
    pub position: Vec3,
    pub radius: f32,
    pub strength: f32,
    pub duration: f32,
    pub elapsed: f32,
    pub direction: Vec2,
}

impl WindSystem {
    pub fn new() -> Self {
        Self {
            direction: Vec2::new(1.0, 0.0),
            strength: 1.0,
            turbulence: 0.3,
            gusts: VecDeque::new(),
            time: 0.0,
            gust_cooldown: 0.0,
        }
    }

    pub fn with_direction(mut self, direction: Vec2) -> Self {
        self.direction = direction.normalize();
        self
    }

    pub fn with_strength(mut self, strength: f32) -> Self {
        self.strength = strength.clamp(0.0, 10.0);
        self
    }

    pub fn with_turbulence(mut self, turbulence: f32) -> Self {
        self.turbulence = turbulence.clamp(0.0, 1.0);
        self
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;

        if self.gust_cooldown > 0.0 {
            self.gust_cooldown -= dt;
        }

        for gust in &mut self.gusts {
            gust.elapsed += dt;
        }

        self.gusts.retain(|g| g.elapsed < g.duration);
    }

    pub fn get_wind_at(&self, position: Vec3) -> Vec3 {
        let base_wind = Vec3::new(self.direction.x, 0.0, self.direction.y) * self.strength;

        let turbulence_offset = Vec3::new(
            self.turbulence * (self.time * 1.1).sin(),
            0.0,
            self.turbulence * (self.time * 1.3).cos(),
        ) * self.strength;

        let mut gust_force = Vec3::ZERO;
        for gust in &self.gusts {
            let dist = position.distance(gust.position);
            if dist < gust.radius {
                let falloff = 1.0 - (dist / gust.radius);
                let gust_strength = gust.strength * falloff * (1.0 - gust.elapsed / gust.duration);
                gust_force += Vec3::new(gust.direction.x, 0.0, gust.direction.y) * gust_strength;
            }
        }

        base_wind + turbulence_offset + gust_force
    }

    pub fn get_2d_wind_at(&self, x: f32, z: f32) -> Vec2 {
        let wind_vec = self.get_wind_at(Vec3::new(x, 0.0, z));
        Vec2::new(wind_vec.x, wind_vec.z)
    }

    pub fn spawn_gust(&mut self, position: Vec3, radius: f32, strength: f32, duration: f32) {
        if self.gust_cooldown > 0.0 {
            return;
        }

        self.gusts.push_back(WindGust {
            position,
            radius,
            strength,
            duration,
            elapsed: 0.0,
            direction: self.direction,
        });

        self.gust_cooldown = 0.5;
    }

    pub fn gust_count(&self) -> usize {
        self.gusts.len()
    }

    pub fn clear_gusts(&mut self) {
        self.gusts.clear();
    }
}

impl Default for WindSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl WindGust {
    pub fn new(position: Vec3, radius: f32, strength: f32, duration: f32) -> Self {
        Self {
            position,
            radius,
            strength,
            duration,
            elapsed: 0.0,
            direction: Vec2::new(1.0, 0.0),
        }
    }

    pub fn with_direction(mut self, direction: Vec2) -> Self {
        self.direction = direction.normalize();
        self
    }

    pub fn progress(&self) -> f32 {
        if self.duration <= 0.0 {
            1.0
        } else {
            self.elapsed / self.duration
        }
    }

    pub fn is_active(&self) -> bool {
        self.elapsed < self.duration
    }
}

pub struct WindConfig {
    pub base_strength: f32,
    pub gust_frequency: f32,
    pub gust_strength_range: (f32, f32),
    pub gust_radius_range: (f32, f32),
    pub turbulence_strength: f32,
}

impl Default for WindConfig {
    fn default() -> Self {
        Self {
            base_strength: 1.0,
            gust_frequency: 0.2,
            gust_strength_range: (0.5, 2.0),
            gust_radius_range: (5.0, 20.0),
            turbulence_strength: 0.3,
        }
    }
}
