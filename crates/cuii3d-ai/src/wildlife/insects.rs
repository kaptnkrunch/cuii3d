//! Insect Behaviors — Bees, fireflies, and other insects.

use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InsectType {
    Butterfly,
    Bee,
    Beetle,
    Ant,
    Mosquito,
    Firefly,
    Dragonfly,
    Moth,
}

impl InsectType {
    pub fn is_swarm(&self) -> bool {
        matches!(
            self,
            InsectType::Bee | InsectType::Ant | InsectType::Mosquito
        )
    }

    pub fn is_nocturnal(&self) -> bool {
        matches!(
            self,
            InsectType::Firefly | InsectType::Moth | InsectType::Mosquito
        )
    }
}

pub struct InsectBehavior {
    pub insect_type: InsectType,
    pub flight_enabled: bool,
    pub swarm_enabled: bool,
    pub glow_intensity: f32,
    pub wander_radius: f32,
    pub attraction_point: Option<Vec3>,
}

impl InsectBehavior {
    pub fn new(insect_type: InsectType) -> Self {
        Self {
            insect_type,
            flight_enabled: true,
            swarm_enabled: insect_type.is_swarm(),
            glow_intensity: 0.0,
            wander_radius: 10.0,
            attraction_point: None,
        }
    }

    pub fn with_glow(mut self, intensity: f32) -> Self {
        self.glow_intensity = intensity;
        self
    }

    pub fn with_attraction(mut self, point: Vec3) -> Self {
        self.attraction_point = Some(point);
        self
    }
}

pub struct BeeSwarm {
    pub bees: Vec<Bee>,
    pub hive_position: Vec3,
    pub target_position: Option<Vec3>,
    pub foraging_mode: bool,
    pub scout_count: u32,
}

impl BeeSwarm {
    pub fn new(hive_position: Vec3, size: u32) -> Self {
        let mut bees = Vec::with_capacity(size as usize);

        for i in 0..size {
            let offset = Vec3::new(
                (rand_float() - 0.5) * 5.0,
                (rand_float() - 0.5) * 3.0,
                (rand_float() - 0.5) * 5.0,
            );
            bees.push(Bee::new(i as u64, hive_position + offset));
        }

        Self {
            bees,
            hive_position,
            target_position: None,
            foraging_mode: false,
            scout_count: 3,
        }
    }

    pub fn set_target(&mut self, target: Vec3) {
        self.target_position = Some(target);
        self.foraging_mode = true;
    }

    pub fn return_to_hive(&mut self) {
        self.target_position = Some(self.hive_position);
        self.foraging_mode = false;
    }

    pub fn update(&mut self, dt: f32, flowers: &[Vec3]) {
        for bee in &mut self.bees {
            if let Some(target) = self.target_position {
                let direction = (target - bee.position).normalize();
                bee.velocity = direction * bee.speed;
            } else {
                bee.velocity = bee.wander(dt);
            }

            if self.foraging_mode && !flowers.is_empty() {
                let nearest_flower = flowers.iter().min_by(|a, b| {
                    let dist_a = bee.position.distance(**a);
                    let dist_b = bee.position.distance(**b);
                    dist_a.partial_cmp(&dist_b).unwrap()
                });

                if let Some(flower) = nearest_flower {
                    let to_flower = (*flower - bee.position).normalize();
                    bee.velocity = (bee.velocity + to_flower * 2.0).normalize() * bee.speed;
                }
            }

            bee.position += bee.velocity * dt;
            bee.energy -= dt * 0.1;

            if bee.position.distance(self.hive_position) > 50.0 {
                let home_dir = (self.hive_position - bee.position).normalize();
                bee.velocity = home_dir * bee.speed;
            }

            bee.time_since_nectar += dt;
        }
    }

    pub fn bee_count(&self) -> usize {
        self.bees.len()
    }
}

#[derive(Debug, Clone)]
pub struct Bee {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub energy: f32,
    pub speed: f32,
    pub carrying_nectar: bool,
    pub time_since_nectar: f32,
    pub wander_angle: f32,
}

impl Bee {
    pub fn new(id: u64, position: Vec3) -> Self {
        Self {
            id,
            position,
            velocity: Vec3::ZERO,
            energy: 100.0,
            speed: 3.0,
            carrying_nectar: false,
            time_since_nectar: 0.0,
            wander_angle: 0.0,
        }
    }

    pub fn wander(&mut self, dt: f32) -> Vec3 {
        let angle = self.wander_angle + dt * 0.5;
        self.wander_angle = angle;

        let offset = Vec3::new(angle.cos(), 0.0, angle.sin());
        offset * self.speed * 0.5
    }
}

pub struct FireflySwarm {
    pub fireflies: Vec<Firefly>,
    pub pattern_type: LightPattern,
    pub sync_enabled: bool,
}

impl FireflySwarm {
    pub fn new(size: u32, center: Vec3) -> Self {
        let mut fireflies = Vec::with_capacity(size as usize);

        for i in 0..size {
            let offset = Vec3::new(
                (rand_float() - 0.5) * 30.0,
                rand_float() * 10.0 + 2.0,
                (rand_float() - 0.5) * 30.0,
            );
            fireflies.push(Firefly::new(i as u64, center + offset, i as f32));
        }

        Self {
            fireflies,
            pattern_type: LightPattern::Random,
            sync_enabled: false,
        }
    }

    pub fn update(&mut self, dt: f32, time: f32) {
        for firefly in &mut self.fireflies {
            firefly.update(dt, time, self.sync_enabled);
        }
    }

    pub fn set_pattern(&mut self, pattern: LightPattern) {
        self.pattern_type = pattern;
    }
}

#[derive(Debug, Clone)]
pub struct Firefly {
    pub id: u64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub brightness: f32,
    pub flash_period: f32,
    pub phase_offset: f32,
    pub base_height: f32,
}

impl Firefly {
    pub fn new(id: u64, position: Vec3, phase_offset: f32) -> Self {
        Self {
            id,
            position,
            velocity: Vec3::ZERO,
            brightness: 0.0,
            flash_period: 3.0 + rand_float() * 2.0,
            phase_offset,
            base_height: position.y,
        }
    }

    pub fn update(&mut self, dt: f32, time: f32, sync: bool) {
        let phase = if sync {
            (time + self.phase_offset) / self.flash_period
        } else {
            (time + self.phase_offset * rand_float()) / self.flash_period
        };

        let cycle = phase.fract();
        if cycle < 0.1 {
            self.brightness = (cycle * 10.0).min(1.0);
        } else if cycle < 0.3 {
            self.brightness = 1.0;
        } else if cycle < 0.4 {
            self.brightness = (1.0 - (cycle - 0.3) * 10.0).max(0.0);
        } else {
            self.brightness = 0.0;
        }

        self.velocity.y = ((time * 0.5 + self.phase_offset).sin()) * 0.5;
        self.position.y = self.base_height + self.velocity.y;
        self.position.x += (time * 0.3 + self.id as f32).sin() * dt;
        self.position.z += (time * 0.4 + self.id as f32).cos() * dt;
    }
}

#[derive(Debug, Clone, Copy)]
pub enum LightPattern {
    Random,
    Synchronized,
    Wave,
    Heartbeat,
}

thread_local! {
    static RNG: std::cell::UnsafeCell<u64> = std::cell::UnsafeCell::new(9999999);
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
