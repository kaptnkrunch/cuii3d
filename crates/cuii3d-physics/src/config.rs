//! Physics configuration settings.
//!
//! Centralizes all tunable parameters for the physics engine to avoid magic numbers
//! and enable runtime configuration loading.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhysicsConfig {
    // --- Combustion Settings ---
    pub convection_up: f32,
    pub convection_down: f32,
    pub convection_mid: f32,
    pub diffusion_coeff: f32,
    pub radiation_coeff: f32,
    pub expansion_alpha: f32,
    pub buoyancy_magnitude: f32,
    pub drag: f32,
    pub cooling_rate: f32,

    // --- Neural Dynamics Constraints ---
    pub max_linear_velocity: f32,
    pub max_angular_velocity: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            convection_up: 1.2,
            convection_down: 0.5,
            convection_mid: 1.0,
            diffusion_coeff: 0.1,
            radiation_coeff: 1e-11,
            expansion_alpha: 0.05,
            buoyancy_magnitude: 0.01,
            drag: 0.5,
            cooling_rate: 0.02,
            max_linear_velocity: 100.0,
            max_angular_velocity: 20.0,
        }
    }
}
