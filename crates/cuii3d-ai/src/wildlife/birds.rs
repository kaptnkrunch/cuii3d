//! Bird Behaviors — Flocking, flying, and songs.

use glam::Vec3;

#[derive(Debug, Clone)]
pub struct BirdBehavior {
    pub species_id: u32,
    pub flight_enabled: bool,
    pub flocking_enabled: bool,
    pub flocking: FlockingConfig,
    pub migration_route: Option<MigrationRoute>,
    pub perch_preferences: Vec<PerchType>,
    pub song_enabled: bool,
    pub wing_speed: f32,
    pub glide_ratio: f32,
}

impl BirdBehavior {
    pub fn new(species_id: u32) -> Self {
        Self {
            species_id,
            flight_enabled: true,
            flocking_enabled: true,
            flocking: FlockingConfig::default(),
            migration_route: None,
            perch_preferences: vec![PerchType::Branch, PerchType::Wire],
            song_enabled: true,
            wing_speed: 10.0,
            glide_ratio: 8.0,
        }
    }

    pub fn with_flocking(mut self, flocking: FlockingConfig) -> Self {
        self.flocking = flocking;
        self
    }

    pub fn with_migration(mut self, route: MigrationRoute) -> Self {
        self.migration_route = Some(route);
        self
    }

    pub fn with_flight_stats(mut self, wing_speed: f32, glide_ratio: f32) -> Self {
        self.wing_speed = wing_speed;
        self.glide_ratio = glide_ratio;
        self
    }
}

#[derive(Debug, Clone)]
pub struct FlockingConfig {
    pub cohesion_weight: f32,
    pub separation_weight: f32,
    pub alignment_weight: f32,
    pub max_speed: f32,
    pub perception_radius: f32,
    pub min_separation: f32,
}

impl Default for FlockingConfig {
    fn default() -> Self {
        Self {
            cohesion_weight: 0.8,
            separation_weight: 1.2,
            alignment_weight: 0.6,
            max_speed: 10.0,
            perception_radius: 20.0,
            min_separation: 2.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MigrationRoute {
    pub waypoints: Vec<Vec3>,
    pub current_index: usize,
    pub season: cuii3d_common::wildlife_types::Season,
}

impl MigrationRoute {
    pub fn new(waypoints: Vec<Vec3>) -> Self {
        Self {
            waypoints,
            current_index: 0,
              season: cuii3d_common::wildlife_types::Season::Autumn,
        }
    }

    pub fn get_current_target(&self) -> Option<Vec3> {
        self.waypoints.get(self.current_index).copied()
    }

    pub fn advance(&mut self) {
        if self.current_index < self.waypoints.len() - 1 {
            self.current_index += 1;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PerchType {
    Branch,
    Wire,
    Building,
    Ground,
    Rock,
}

pub struct FlockingSystem {
    boids: Vec<Boid>,
    config: FlockingConfig,
}

impl FlockingSystem {
    pub fn new(config: FlockingConfig) -> Self {
        Self {
            boids: Vec::new(),
            config,
        }
    }

    pub fn add_boid(&mut self, boid: Boid) {
        self.boids.push(boid);
    }

    pub fn update(&mut self, dt: f32) {
        let mut new_velocities: Vec<Vec3> = Vec::with_capacity(self.boids.len());

        for i in 0..self.boids.len() {
            let cohesion = self.calculate_cohesion(i);
            let separation = self.calculate_separation(i);
            let alignment = self.calculate_alignment(i);

            let acceleration = cohesion * self.config.cohesion_weight
                + separation * self.config.separation_weight
                + alignment * self.config.alignment_weight;

            let new_velocity = (self.boids[i].velocity + acceleration * dt)
                .clamp_length_max(self.config.max_speed);

            new_velocities.push(new_velocity);
        }

        for (i, velocity) in new_velocities.into_iter().enumerate() {
            self.boids[i].velocity = velocity;
            self.boids[i].position += velocity * dt;
        }
    }

    fn calculate_cohesion(&self, index: usize) -> Vec3 {
        let mut center = Vec3::ZERO;
        let mut count = 0;

        for (i, boid) in self.boids.iter().enumerate() {
            if i != index && self.is_visible(index, i) {
                center += boid.position;
                count += 1;
            }
        }

        if count > 0 {
            center /= count as f32;
            (center - self.boids[index].position).normalize()
        } else {
            Vec3::ZERO
        }
    }

    fn calculate_separation(&self, index: usize) -> Vec3 {
        let mut separation = Vec3::ZERO;
        let mut count = 0;

        for (i, boid) in self.boids.iter().enumerate() {
            if i != index && self.is_visible(index, i) {
                let distance = self.boids[index].position.distance(boid.position);
                if distance < self.config.min_separation {
                    separation -= (boid.position - self.boids[index].position) / distance;
                    count += 1;
                }
            }
        }

        if count > 0 {
            separation.normalize()
        } else {
            Vec3::ZERO
        }
    }

    fn calculate_alignment(&self, index: usize) -> Vec3 {
        let mut avg_velocity = Vec3::ZERO;
        let mut count = 0;

        for (i, boid) in self.boids.iter().enumerate() {
            if i != index && self.is_visible(index, i) {
                avg_velocity += boid.velocity;
                count += 1;
            }
        }

        if count > 0 {
            avg_velocity = avg_velocity / count as f32;
            avg_velocity.normalize()
        } else {
            Vec3::ZERO
        }
    }

    fn is_visible(&self, from: usize, to: usize) -> bool {
        self.boids[from].position.distance(self.boids[to].position) < self.config.perception_radius
    }

    pub fn boid_count(&self) -> usize {
        self.boids.len()
    }

    pub fn get_boids(&self) -> &[Boid] {
        &self.boids
    }
}

impl Default for FlockingSystem {
    fn default() -> Self {
        Self::new(FlockingConfig::default())
    }
}

#[derive(Debug, Clone)]
pub struct Boid {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub target: Option<Vec3>,
    pub flock_id: u64,
}

impl Boid {
    pub fn new(id: u64, position: Vec3, flock_id: u64) -> Self {
        Self {
            id,
            position,
            velocity: Vec3::ZERO,
            target: None,
            flock_id,
        }
    }
}

pub struct BirdSong {
    pub species_id: u32,
    pub frequency: f32,
    pub duration: f32,
    pub intensity: f32,
    pub time_since_last: f32,
}

impl BirdSong {
    pub fn new(species_id: u32) -> Self {
        Self {
            species_id,
            frequency: 2000.0,
            duration: 0.5,
            intensity: 0.5,
            time_since_last: 0.0,
        }
    }

    pub fn should_sing(&self, time_of_day: f32, is_alone: bool) -> bool {
        let dawn = time_of_day > 5.0 && time_of_day < 7.0;
        let dusk = time_of_day > 18.0 && time_of_day < 20.0;

        dawn || dusk || (is_alone && rand_float() > 0.99)
    }

    pub fn update(&mut self, dt: f32) {
        self.time_since_last += dt;
    }
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(8888888);
}

fn rand_float() -> f32 {
    RNG.with(|s| {
        let state = unsafe { &mut *s.get() };
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state % 1000000) as f32 / 1000000.0
    })
}
