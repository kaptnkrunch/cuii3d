//! HybridLevelGenerator — Mixed Procedural + Generative Level Creation
//!
//!Provides two generation modes:
//!- Procedural: Fast room-based level generation using BSP-style algorithms
//!- Generative: Neural network-driven material/texture generation (placeholder)

use cuii3d_ecs::{Entity, World, Transform};
use cuii3d_math::stats;
use cuii3d_math::fractal::{fbm, FractalParams};
use glam::{Vec2, Vec3};
use rand::SeedableRng;

#[derive(Clone, Debug)]
struct Room {
    pos: Vec3,
    size: Vec2,
}

pub struct HybridLevelGenerator {
    fractal_params: FractalParams,
    world_size: u32,
    unit_scale: f32,
}

impl HybridLevelGenerator {
    pub fn new() -> Self {
        Self {
            fractal_params: FractalParams::default(),
            world_size: 10000,
            unit_scale: 0.5,
        }
    }

    pub fn generate(&self, seed: u64, world: &mut World) -> Vec<Entity> {
        let mut entities = Vec::new();
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);

        let rooms = self.generate_procedural_base(&mut rng);

        for room in &rooms {
            let fractal_height = fbm(Vec2::new(room.pos.x, room.pos.z), &self.fractal_params, seed);
            let _topological_valid = self.check_topological_constraints(room);

            if true {
                let latent = self.generate_latent_vector(&mut rng);
                let material_id = self.hash_latent(&latent);
                let room_entities =
                    self.spawn_room_entities(world, room, material_id, &latent, fractal_height);
                entities.extend(room_entities);
            }
        }
        entities
    }

    fn generate_procedural_base<R: rand::Rng>(&self, rng: &mut R) -> Vec<Room> {
        let mut rooms = Vec::new();
        let num_rooms = rng.gen_range(8..24);

        for _ in 0..num_rooms {
            let x = stats::scale_value(rng.gen_range(0..self.world_size.saturating_sub(800)) as f32, self.unit_scale);

            let z = stats::scale_value(rng.gen_range(0..self.world_size.saturating_sub(800)) as f32, self.unit_scale);

            let w = stats::scale_value(rng.gen_range(400..1200) as f32, self.unit_scale);

            let d = stats::scale_value(rng.gen_range(400..1200) as f32, self.unit_scale);

            rooms.push(Room {
                pos: Vec3::new(x, 0.0, z),
                size: Vec2::new(w, d),
            });
        }
        rooms
    }

    fn generate_latent_vector<R: rand::Rng>(&self, rng: &mut R) -> Vec<f32> {
        (0..32).map(|_| rng.gen::<f32>()).collect()
    }

    fn hash_latent(&self, latent: &[f32]) -> u32 {
        let hash = latent
            .iter()
            .fold(0u64, |acc, &v| acc.wrapping_add((v * 1000.0) as u64));
        stats::modulo_u64(hash, 1000) as u32
    }

    fn spawn_room_entities(
        &self,
        world: &mut World,
        room: &Room,
        _material_id: u32,
        _latent: &[f32],
        _fractal_height: f32,
    ) -> Vec<Entity> {
        let floor = world.spawn();
        let mut transform = Transform::default();
        transform.position = room.pos.into();
        transform.scale = Vec3::new(room.size.x, 0.1, room.size.y).into();
        world.insert(floor, transform);
        vec![floor]
    }

    fn check_topological_constraints(&self, _room: &Room) -> bool {
        true
    }
}