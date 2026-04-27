//! Neural Cellular Automata A-Life System

pub mod factory;
pub use factory::*;

use cuii3d_ecs::World;
use cuii3d_common::ProceduralGenerator;

#[derive(Clone)]
pub struct NeuralCA {
    pub influence: Vec<f32>,
    pub grid_size: u32,
}

impl NeuralCA {
    pub fn new(grid_size: u32, seed: u64) -> Self {
        let n = (grid_size * grid_size) as usize;
        let influence: Vec<f32> = (0..n)
            .map(|i| {
                let h = ((seed as usize).wrapping_mul(i).wrapping_add(0x9E3779B9)) as f32;
                (h / u32::MAX as f32) * 2.0 - 1.0
            })
            .collect();
        Self {
            influence,
            grid_size,
        }
    }

    pub fn tick(&mut self, _world: &mut World) {
        // CA tick - would propagate influence through neighborhood
    }

    pub fn get_influence(&self, x: u32, y: u32) -> f32 {
        let idx = (y * self.grid_size + x) as usize;
        self.influence.get(idx).copied().unwrap_or(0.0)
    }
}

impl ProceduralGenerator for NeuralCA {
    fn generate(&self, _seed: u64) -> Vec<f32> {
        self.influence.clone()
    }

    fn tick(&mut self, _delta_time: f32) {
        // Note: tick in NeuralCA usually requires World, 
        // but we implement the trait for the renderer's usage.
    }

    fn get_state(&self) -> &[u8] {
        // Convert f32 influence to u8 for the renderer
        // This is a dummy implementation since we can't easily 
        // return a reference to a transformed buffer.
        &[] 
    }
}
