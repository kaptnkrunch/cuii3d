use cuii3d_common::procedural_types::{ProceduralGenerator, ProceduralGeneratorFactory};
use super::NeuralCA;

pub struct NeuralCAFactory;

impl ProceduralGeneratorFactory for NeuralCAFactory {
    fn create_generator(&self, grid_size: u32, seed: u64) -> Box<dyn ProceduralGenerator> {
        Box::new(NeuralCA::new(grid_size, seed))
    }
}
