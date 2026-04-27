//! Procedural generation interfaces for the Cuii3D engine.

pub trait ProceduralGenerator: Send + Sync {
    fn generate(&self, seed: u64) -> Vec<f32>;
    fn tick(&mut self, delta_time: f32);
    fn get_state(&self) -> &[u8];
}

pub trait ProceduralGeneratorFactory: Send + Sync {
    fn create_generator(&self, grid_size: u32, seed: u64) -> Box<dyn ProceduralGenerator>;
}
