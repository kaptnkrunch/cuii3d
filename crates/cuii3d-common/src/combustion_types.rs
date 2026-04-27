//! Combustion and thermal interfaces for the Cuii3D engine.
//!
//! These traits define the behavior of combustion solvers, allowing the render
//! and physics systems to communicate without direct concrete dependencies.

use crate::sdf_types::MapSdfScene;

pub trait CombustionInterface: Send + Sync {
    fn step(&mut self, dt: f32);
    fn get_temperature_at(&self, world_pos: [f32; 3]) -> f32;
    fn grid_size(&self) -> [usize; 3];
    fn get_index(&self, x: usize, y: usize, z: usize) -> usize;
    fn populate_fuel_from_sdf(&mut self, scene: &MapSdfScene);
    fn set_scene_spatial(&mut self, scene: &MapSdfScene);
    fn ignite_at(&mut self, world_pos: [f32; 3], temperature: f32);
}

pub trait CombustionSolverFactory {
    fn create_solver(&self, grid_size: [usize; 3], cell_size: f32) -> Box<dyn CombustionInterface>;
}
