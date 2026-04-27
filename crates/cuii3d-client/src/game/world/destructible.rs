//! Destructible world objects - health, fracture, and debris systems.

use crate::game::weapons::{Collidable, HitLocation};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialType {
    Wood,
    Glass,
    Metal,
    Concrete,
    Lattice,
}

impl MaterialType {
    pub fn base_health(&self) -> f32 {
        match self {
            MaterialType::Wood => 50.0,
            MaterialType::Glass => 20.0,
            MaterialType::Metal => 150.0,
            MaterialType::Concrete => 200.0,
            MaterialType::Lattice => 100.0,
        }
    }

    pub fn debris_weight(&self) -> f32 {
        match self {
            MaterialType::Wood => 10.0,
            MaterialType::Glass => 5.0,
            MaterialType::Metal => 50.0,
            MaterialType::Concrete => 100.0,
            MaterialType::Lattice => 30.0,
        }
    }

    pub fn fracture_pattern(&self) -> FracturePattern {
        match self {
            MaterialType::Wood => FracturePattern::Splinter { num_pieces: 8 },
            MaterialType::Glass => FracturePattern::Shatter { num_pieces: 16 },
            MaterialType::Metal => FracturePattern::Bend { threshold: 0.3 },
            MaterialType::Concrete => FracturePattern::Crack { num_breaks: 4 },
            MaterialType::Lattice => FracturePattern::Crystal { regen_rate: 2.0 },
        }
    }

    pub fn can_regenerate(&self) -> bool {
        matches!(self, MaterialType::Lattice)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FracturePattern {
    Splinter { num_pieces: u32 },
    Shatter { num_pieces: u32 },
    Bend { threshold: f32 },
    Crack { num_breaks: u32 },
    Crystal { regen_rate: f32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Destructible {
    pub entity_id: u64,
    pub health: f32,
    pub max_health: f32,
    pub material: MaterialType,
    pub position: Vec3,
    pub size: Vec3,
    pub support_depth: u32,
    pub is_destroyed: bool,
    pub regeneration_delay: f32,
    pub regeneration_rate: f32,
    pub time_since_damage: f32,
}

impl Destructible {
    pub fn new(
        entity_id: u64,
        position: Vec3,
        size: Vec3,
        material: MaterialType,
        support_depth: u32,
    ) -> Self {
        let max_health = material.base_health() * (1.0 + support_depth as f32 * 0.5);
        Self {
            entity_id,
            health: max_health,
            max_health,
            material,
            position,
            size,
            support_depth,
            is_destroyed: false,
            regeneration_delay: 5.0,
            regeneration_rate: 2.0,
            time_since_damage: f32::MAX,
        }
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        if self.is_destroyed {
            return false;
        }

        self.health -= damage;
        self.time_since_damage = 0.0;

        if self.health <= 0.0 {
            self.health = 0.0;
            self.is_destroyed = true;
            true
        } else {
            false
        }
    }

    pub fn repair(&mut self, amount: f32) {
        if self.is_destroyed {
            return;
        }
        self.health = (self.health + amount).min(self.max_health);
    }

    pub fn health_percent(&self) -> f32 {
        if self.max_health > 0.0 {
            self.health / self.max_health
        } else {
            0.0
        }
    }

    pub fn is_at_risk(&self) -> bool {
        self.health_percent() < 0.3
    }

    pub fn update(&mut self, dt: f32) {
        self.time_since_damage += dt;

        if self.is_destroyed && self.material.can_regenerate() {
            if self.time_since_damage >= self.regeneration_delay {
                self.health += self.regeneration_rate * dt;
                self.health = self.health.min(self.max_health);

                if self.health >= self.max_health {
                    self.is_destroyed = false;
                }
            }
        }
    }

    pub fn get_debris_positions(&self) -> Vec<Vec3> {
        if !self.is_destroyed {
            return Vec::new();
        }

        let pattern = self.material.fracture_pattern();
        match pattern {
            FracturePattern::Splinter { num_pieces } => self.generate_splinter_debris(num_pieces),
            FracturePattern::Shatter { num_pieces } => self.generate_shatter_debris(num_pieces),
            _ => vec![self.position],
        }
    }

    fn generate_splinter_debris(&self, num_pieces: u32) -> Vec<Vec3> {
        let mut positions = Vec::new();
        let half_size = self.size * 0.5;

        for i in 0..num_pieces {
            let offset = Vec3::new(
                (i as f32 % 4.0 - 2.0) * half_size.x * 0.3,
                -(i as f32) * 0.2,
                ((i / 4) as f32 - 1.5) * half_size.z * 0.3,
            );
            positions.push(self.position + offset);
        }
        positions
    }

    fn generate_shatter_debris(&self, num_pieces: u32) -> Vec<Vec3> {
        let mut positions = Vec::new();
        let half_size = self.size * 0.5;

        for i in 0..num_pieces {
            let angle = (i as f32 / num_pieces as f32) * std::f32::consts::TAU;
            let radius = half_size.x * 0.5 + rand::random::<f32>() * half_size.x * 0.5;
            let offset = Vec3::new(
                angle.cos() * radius,
                rand::random::<f32>() * half_size.y * 0.5,
                angle.sin() * radius,
            );
            positions.push(self.position + offset);
        }
        positions
    }
}

#[derive(Debug, Clone)]
pub struct DebrisChunk {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub rotation: glam::Quat,
    pub angular_velocity: Vec3,
    pub size: Vec3,
    pub material: MaterialType,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub is_active: bool,
}

impl DebrisChunk {
    pub fn new(
        id: u64,
        position: Vec3,
        velocity: Vec3,
        size: Vec3,
        material: MaterialType,
        lifetime: f32,
    ) -> Self {
        Self {
            id,
            position,
            velocity,
            rotation: glam::Quat::from_euler(
                glam::EulerRot::XYZ,
                rand::random::<f32>() * std::f32::consts::TAU,
                rand::random::<f32>() * std::f32::consts::TAU,
                rand::random::<f32>() * std::f32::consts::TAU,
            ),
            angular_velocity: Vec3::new(
                rand::random::<f32>() * 10.0 - 5.0,
                rand::random::<f32>() * 10.0 - 5.0,
                rand::random::<f32>() * 10.0 - 5.0,
            ),
            size,
            material,
            lifetime,
            max_lifetime: lifetime,
            is_active: true,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.is_active {
            return;
        }

        let gravity = Vec3::new(0.0, -9.8, 0.0);
        self.velocity += gravity * dt;
        self.position += self.velocity * dt;

        let euler = self.angular_velocity * dt;
        let delta_rot = glam::Quat::from_euler(glam::EulerRot::XYZ, euler.x, euler.y, euler.z);
        self.rotation = delta_rot * self.rotation;

        self.lifetime -= dt;
        if self.lifetime <= 0.0 {
            self.is_active = false;
        }
    }

    pub fn is_on_ground(&self, ground_y: f32) -> bool {
        self.position.y <= ground_y
    }
}

#[derive(Clone)]
struct DebrisSpawnInfo {
    positions: Vec<Vec3>,
    size: Vec3,
    material: MaterialType,
}

impl Collidable for Destructible {
    fn take_damage(&mut self, damage: f32, location: HitLocation) -> bool {
        let multiplier = match location {
            HitLocation::Head => 2.5,
            HitLocation::Body => 1.0,
            HitLocation::Legs => 0.75,
        };
        self.take_damage(damage * multiplier)
    }

    fn get_height(&self) -> f32 {
        self.size.y
    }

    fn get_position(&self) -> Vec3 {
        self.position
    }
}

pub struct DestructibleManager {
    destructibles: Vec<Destructible>,
    debris: Vec<DebrisChunk>,
    next_id: u64,
}

impl Default for DestructibleManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DestructibleManager {
    pub fn new() -> Self {
        Self {
            destructibles: Vec::new(),
            debris: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn(
        &mut self,
        position: Vec3,
        size: Vec3,
        material: MaterialType,
        support_depth: u32,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let destructible = Destructible::new(id, position, size, material, support_depth);
        self.destructibles.push(destructible);
        id
    }

    pub fn damage(&mut self, entity_id: u64, damage: f32) -> bool {
        // Collect debris info while destructibles is borrowed, then drop the
        // borrow before calling spawn_debris (which also borrows self).
        let result = self
            .destructibles
            .iter_mut()
            .find(|d| d.entity_id == entity_id)
            .map(|d| {
                let destroyed = d.take_damage(damage);
                let info = if destroyed {
                    Some(DebrisSpawnInfo {
                        positions: d.get_debris_positions(),
                        size: d.size,
                        material: d.material,
                    })
                } else {
                    None
                };
                (destroyed, info)
            });

        match result {
            Some((destroyed, Some(info))) => {
                self.spawn_debris(info);
                destroyed
            }
            Some((destroyed, None)) => destroyed,
            None => false,
        }
    }

    pub fn damage_at_position(&mut self, position: Vec3, radius: f32, damage: f32) -> Vec<u64> {
        // Phase 1: apply damage, collect infos — no spawn_debris call yet.
        let mut destroyed_ids = Vec::new();
        let mut pending_debris: Vec<DebrisSpawnInfo> = Vec::new();

        for d in &mut self.destructibles {
            if d.position.distance(position) <= radius {
                let destroyed_here = d.take_damage(damage);
                if destroyed_here {
                    destroyed_ids.push(d.entity_id);
                    pending_debris.push(DebrisSpawnInfo {
                        positions: d.get_debris_positions(),
                        size: d.size,
                        material: d.material,
                    });
                }
            }
        }

        // Phase 2: borrow of destructibles is released; spawn debris safely.
        for info in pending_debris {
            self.spawn_debris(info);
        }

        destroyed_ids
    }

    fn spawn_debris(&mut self, info: DebrisSpawnInfo) {
        let debris_size = Vec3::new(info.size.x / 4.0, info.size.y / 4.0, info.size.z / 4.0);

        for pos in info.positions {
            let velocity = Vec3::new(
                rand::random::<f32>() * 10.0 - 5.0,
                rand::random::<f32>() * 8.0 + 2.0,
                rand::random::<f32>() * 10.0 - 5.0,
            );

            self.debris.push(DebrisChunk::new(
                self.next_id,
                pos,
                velocity,
                debris_size,
                info.material,
                5.0 + rand::random::<f32>() * 5.0,
            ));
            self.next_id += 1;
        }
    }

    pub fn update(&mut self, dt: f32) {
        for d in &mut self.destructibles {
            d.update(dt);
        }

        for chunk in &mut self.debris {
            chunk.update(dt);
        }

        self.debris.retain(|d| d.is_active);
    }

    pub fn get(&self, entity_id: u64) -> Option<&Destructible> {
        self.destructibles.iter().find(|d| d.entity_id == entity_id)
    }

    pub fn get_mut(&mut self, entity_id: u64) -> Option<&mut Destructible> {
        self.destructibles
            .iter_mut()
            .find(|d| d.entity_id == entity_id)
    }

    pub fn get_debris(&self) -> &[DebrisChunk] {
        &self.debris
    }

    pub fn get_active_destructibles(&self) -> Vec<&Destructible> {
        self.destructibles
            .iter()
            .filter(|d| !d.is_destroyed)
            .collect()
    }

    pub fn clear(&mut self) {
        self.destructibles.clear();
        self.debris.clear();
    }
}
