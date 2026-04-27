//! Combustion and thermal interfaces for the Cuii3D engine.
//!
//! These traits define the behavior of combustion solvers, allowing the render
//! and physics systems to communicate without direct concrete dependencies.

use crate::sdf_types::MapSdfScene;

/// Factors influencing combustion based on current weather conditions.
pub struct WeatherFactors {
    /// Precipitation amount (0.0 = no rain, 1.0 = heavy rain).
    pub precipitation: f32,
    /// Relative humidity percentage (0-100).
    pub humidity: f32,
    /// Wind velocity vector [x, y, z].
    pub wind: [f32; 3],
}

pub trait CombustionInterface: Send + Sync {
    fn step(&mut self, dt: f32, weather: Option<&WeatherFactors>);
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
