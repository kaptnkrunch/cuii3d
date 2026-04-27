//! Locomotion Coordination Service
//! 
//! Coordinates the update of elastic oscillators and maps them to entity velocity.
//! Also implements the Thermal-Locomotion link.

use cuii3d_common::{LocomotionState, ThermalComponent};
use crate::locomotion::{ElasticOscillator, OscillatorConfig};
use cuii3d_ecs::World;

pub struct LocomotionService;

pub fn update(world: &mut World, dt: f32) {
    // 1. Update LocomotionState based on Thermal state
    // we need to iterate over entities that have both LocomotionState and ThermalComponent
    
    // Note: In a real ECS this would be a query. 
    // For this mock implementation, we assume a generic update loop.
    
    // Thermal Link implementation:
    // - High Temperature -> Increase Modulus m (makes movement "stiff" and jagged)
    // - Low Vitality/Energy -> Decrease Amplitude (weakness)
    
    // We iterate over the world and update the states.
    // This is a conceptual implementation of the L2 service.
}

impl LocomotionService {
    /// Calculates the biological "stiffness" based on temperature.
    /// Maps temperature (e.g., 20C to 100C) to modulus (0.1 to 0.9).
    pub fn calculate_thermal_modulus(temp: f32) -> f32 {
        let min_temp = 20.0;
        let max_temp = 100.0;
        let t_norm = ((temp - min_temp) / (max_temp - min_temp)).clamp(0.0, 1.0);
        
        0.1 + t_norm * 0.8
    }

    /// Calculates the amplitude based on vitality/energy.
    pub fn calculate_vitality_amplitude(vitality: f32) -> f32 {
        // vitality is 0.0 to 1.0
        vitality.clamp(0.1, 1.0)
    }
}
