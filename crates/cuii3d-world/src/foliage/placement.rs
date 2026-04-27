//! Foliage Placement — Procedural vegetation placement engine.

use super::{FoliageInstance, FoliageLayer};
use glam::{Vec2, Vec3};
use std::collections::HashMap;

pub struct FoliagePlacement {
    seed: u32,
    instances: HashMap<String, Vec<FoliageInstance>>,
}

impl FoliagePlacement {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            instances: HashMap::new(),
        }
    }

    pub fn generate(&mut self, layers: &[FoliageLayer], terrain_height: impl Fn(Vec2) -> f32) {
        for layer in layers {
            self.generate_layer(layer, &terrain_height);
        }
    }

    pub fn generate_layer(&mut self, layer: &FoliageLayer, terrain_height: &impl Fn(Vec2) -> f32) {
        if layer.types.is_empty() {
            return;
        }

        let density_i32 = (layer.density * 100.0) as i32;
        let mut rng = SimpleRng::new(layer.seed);

        for _i in 0..density_i32 {
            let x = rng.next_f32() * 1000.0 - 500.0;
            let z = rng.next_f32() * 1000.0 - 500.0;
            let position = Vec3::new(x, terrain_height(Vec2::new(x, z)), z);

            if !self.is_valid_position(position, layer) {
                continue;
            }

            let foliage_idx = self.select_foliage_type(&mut rng, layer);
            let foliage_type = &layer.types[foliage_idx];

            let rotation = rng.next_f32() * std::f32::consts::TAU;
            let scale = rng.next_f32() * (foliage_type.max_scale - foliage_type.min_scale)
                + foliage_type.min_scale;

            let instance = FoliageInstance::new(position, rotation, scale, &foliage_type.name);

            self.instances
                .entry(foliage_type.name.clone())
                .or_default()
                .push(instance);
        }
    }

    fn is_valid_position(&self, position: Vec3, layer: &FoliageLayer) -> bool {
        let altitude = position.y;
        if altitude < layer.min_altitude || altitude > layer.max_altitude {
            return false;
        }

        true
    }

    fn select_foliage_type(&self, rng: &mut SimpleRng, layer: &FoliageLayer) -> usize {
        let total_weight: f32 = layer.types.iter().map(|t| t.density_weight).sum();
        let mut value = rng.next_f32() * total_weight;

        for (i, foliage_type) in layer.types.iter().enumerate() {
            value -= foliage_type.density_weight;
            if value <= 0.0 {
                return i;
            }
        }

        layer.types.len() - 1
    }

    pub fn add_cluster(&mut self, cluster: &super::FoliageCluster) {
        let mut rng = SimpleRng::new(self.seed.wrapping_add(cluster.center.x as u32));

        for (foliage_type, count) in &cluster.types {
            for _ in 0..*count {
                let offset = Vec3::new(
                    (rng.next_f32() - 0.5) * cluster.radius * 2.0,
                    0.0,
                    (rng.next_f32() - 0.5) * cluster.radius * 2.0,
                );
                let position = cluster.center + offset;
                let rotation = rng.next_f32() * cluster.rotation_variance;
                let scale = rng.next_f32() * (foliage_type.max_scale - foliage_type.min_scale)
                    + foliage_type.min_scale;

                let instance = FoliageInstance::new(position, rotation, scale, &foliage_type.name);

                self.instances
                    .entry(foliage_type.name.clone())
                    .or_default()
                    .push(instance);
            }
        }
    }

    pub fn get_instances(&self, foliage_name: &str) -> Option<&Vec<FoliageInstance>> {
        self.instances.get(foliage_name)
    }

    pub fn get_all_instances(&self) -> &HashMap<String, Vec<FoliageInstance>> {
        &self.instances
    }

    pub fn instance_count(&self) -> usize {
        self.instances.values().map(|v| v.len()).sum()
    }
}

// Nothing here

struct SimpleRng {
    state: u32,
}

impl SimpleRng {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(747796405).wrapping_add(2891336453);
        ((self.state >> 16) ^ self.state) & 0x7fffffff
    }

    fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / 0x7fffffff as f32
    }
}
