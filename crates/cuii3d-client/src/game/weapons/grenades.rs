//! Grenade system - tactical throwable explosives and utilities.

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GrenadeType {
    Frag,
    Flash,
    Smoke,
    Incendiary,
    Lattice,
}

impl GrenadeType {
    pub fn damage(&self) -> f32 {
        match self {
            GrenadeType::Frag => 100.0,
            GrenadeType::Flash => 0.0,
            GrenadeType::Smoke => 0.0,
            GrenadeType::Incendiary => 50.0,
            GrenadeType::Lattice => 75.0,
        }
    }

    pub fn radius(&self) -> f32 {
        match self {
            GrenadeType::Frag => 5.0,
            GrenadeType::Flash => 8.0,
            GrenadeType::Smoke => 10.0,
            GrenadeType::Incendiary => 4.0,
            GrenadeType::Lattice => 7.0,
        }
    }

    pub fn fuse_time(&self) -> f32 {
        match self {
            GrenadeType::Frag => 3.0,
            GrenadeType::Flash => 1.5,
            GrenadeType::Smoke => 1.0,
            GrenadeType::Incendiary => 2.0,
            GrenadeType::Lattice => 2.5,
        }
    }

    pub fn effect_duration(&self) -> f32 {
        match self {
            GrenadeType::Frag => 0.0,
            GrenadeType::Flash => 3.0,
            GrenadeType::Smoke => 10.0,
            GrenadeType::Incendiary => 5.0,
            GrenadeType::Lattice => 4.0,
        }
    }

    pub fn throw_speed(&self) -> f32 {
        match self {
            GrenadeType::Frag => 25.0,
            GrenadeType::Flash => 30.0,
            GrenadeType::Smoke => 28.0,
            GrenadeType::Incendiary => 22.0,
            GrenadeType::Lattice => 20.0,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            GrenadeType::Frag => "Frag Grenade",
            GrenadeType::Flash => "Flashbang",
            GrenadeType::Smoke => "Smoke Grenade",
            GrenadeType::Incendiary => "Incendiary Grenade",
            GrenadeType::Lattice => "Lattice Splinter",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grenade {
    pub grenade_type: GrenadeType,
    pub position: Vec3,
    pub velocity: Vec3,
    pub time_remaining: f32,
    pub is_active: bool,
    pub owner_id: u64,
}

impl Grenade {
    pub fn new(grenade_type: GrenadeType, position: Vec3, direction: Vec3, owner_id: u64) -> Self {
        let throw_speed = grenade_type.throw_speed();
        Self {
            grenade_type,
            position,
            velocity: direction.normalize() * throw_speed,
            time_remaining: grenade_type.fuse_time(),
            is_active: true,
            owner_id,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.is_active {
            return;
        }

        self.position += self.velocity * dt;
        self.velocity *= 0.98;

        self.time_remaining -= dt;
        if self.time_remaining <= 0.0 {
            self.is_active = false;
        }
    }

    pub fn explode(&mut self) {
        self.is_active = false;
    }

    pub fn is_exploded(&self) -> bool {
        self.time_remaining <= 0.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GrenadeInventory {
    pub frag_count: u8,
    pub flash_count: u8,
    pub smoke_count: u8,
    pub incendiary_count: u8,
    pub lattice_count: u8,
    pub max_per_type: u8,
    pub max_lattice: u8,
}

impl GrenadeInventory {
    pub fn new() -> Self {
        Self {
            frag_count: 2,
            flash_count: 2,
            smoke_count: 2,
            incendiary_count: 1,
            lattice_count: 0,
            max_per_type: 2,
            max_lattice: 1,
        }
    }

    pub fn count(&self, grenade_type: GrenadeType) -> u8 {
        match grenade_type {
            GrenadeType::Frag => self.frag_count,
            GrenadeType::Flash => self.flash_count,
            GrenadeType::Smoke => self.smoke_count,
            GrenadeType::Incendiary => self.incendiary_count,
            GrenadeType::Lattice => self.lattice_count,
        }
    }

    pub fn add(&mut self, grenade_type: GrenadeType) -> bool {
        match grenade_type {
            GrenadeType::Lattice => {
                if self.lattice_count < self.max_lattice {
                    self.lattice_count += 1;
                    true
                } else {
                    false
                }
            }
            _ => {
                if self.frag_count < self.max_per_type
                    || self.flash_count < self.max_per_type
                    || self.smoke_count < self.max_per_type
                    || self.incendiary_count < self.max_per_type
                {
                    match grenade_type {
                        GrenadeType::Frag => self.frag_count += 1,
                        GrenadeType::Flash => self.flash_count += 1,
                        GrenadeType::Smoke => self.smoke_count += 1,
                        GrenadeType::Incendiary => self.incendiary_count += 1,
                        GrenadeType::Lattice => {}
                    }
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn use_grenade(&mut self, grenade_type: GrenadeType) -> bool {
        if self.count(grenade_type) == 0 {
            return false;
        }

        match grenade_type {
            GrenadeType::Lattice => self.lattice_count -= 1,
            GrenadeType::Frag => self.frag_count -= 1,
            GrenadeType::Flash => self.flash_count -= 1,
            GrenadeType::Smoke => self.smoke_count -= 1,
            GrenadeType::Incendiary => self.incendiary_count -= 1,
        }
        true
    }

    pub fn total(&self) -> u8 {
        self.frag_count
            + self.flash_count
            + self.smoke_count
            + self.incendiary_count
            + self.lattice_count
    }

    pub fn has_grenades(&self) -> bool {
        self.total() > 0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrenadeEffect {
    pub grenade_type: GrenadeType,
    pub position: Vec3,
    pub duration: f32,
    pub time_elapsed: f32,
    pub affected_entities: Vec<u64>,
}

impl GrenadeEffect {
    pub fn new(grenade_type: GrenadeType, position: Vec3) -> Self {
        Self {
            grenade_type,
            position,
            duration: grenade_type.effect_duration(),
            time_elapsed: 0.0,
            affected_entities: Vec::new(),
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time_elapsed += dt;
    }

    pub fn is_active(&self) -> bool {
        self.time_elapsed < self.duration
    }

    pub fn is_in_radius(&self, position: Vec3) -> bool {
        position.distance(self.position) <= self.grenade_type.radius()
    }

    pub fn apply_effect(&mut self, entity_id: u64) {
        if !self.affected_entities.contains(&entity_id) {
            self.affected_entities.push(entity_id);
        }
    }

    pub fn has_applied_to(&self, entity_id: u64) -> bool {
        self.affected_entities.contains(&entity_id)
    }
}

pub struct GrenadeSystem {
    grenades: Vec<Grenade>,
    effects: Vec<GrenadeEffect>,
    next_id: u64,
}

impl Default for GrenadeSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl GrenadeSystem {
    pub fn new() -> Self {
        Self {
            grenades: Vec::new(),
            effects: Vec::new(),
            next_id: 0,
        }
    }

    pub fn throw(
        &mut self,
        grenade_type: GrenadeType,
        position: Vec3,
        direction: Vec3,
        owner_id: u64,
    ) -> Option<u64> {
        let grenade = Grenade::new(grenade_type, position, direction, owner_id);
        let id = self.next_id;
        self.next_id += 1;
        self.grenades.push(grenade);
        Some(id)
    }

    pub fn update(&mut self, dt: f32) {
        for grenade in &mut self.grenades {
            grenade.update(dt);

            if grenade.is_exploded() && grenade.is_active {
                let effect = GrenadeEffect::new(grenade.grenade_type, grenade.position);
                self.effects.push(effect);
                grenade.is_active = false;
            }
        }

        for effect in &mut self.effects {
            effect.update(dt);
        }

        self.grenades.retain(|g| g.is_active);
        self.effects.retain(|e| e.is_active());
    }

    pub fn get_grenades(&self) -> &[Grenade] {
        &self.grenades
    }

    pub fn get_effects(&self) -> &[GrenadeEffect] {
        &self.effects
    }

    pub fn get_active_effects_at(&self, position: Vec3) -> Vec<&GrenadeEffect> {
        self.effects
            .iter()
            .filter(|e| e.is_in_radius(position))
            .collect()
    }

    pub fn clear(&mut self) {
        self.grenades.clear();
        self.effects.clear();
    }

    pub fn count(&self) -> usize {
        self.grenades.len()
    }
}
