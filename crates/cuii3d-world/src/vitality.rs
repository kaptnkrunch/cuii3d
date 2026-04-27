//! Vitality simulation service.
//!
//! This service implements the energy, exertion, and exhaustion loop,
//! coordinating between L1-Common types and L1-Math.

use cuii3d_common::wildlife_types::VitalitySimulationService;
use cuii3d_common::vitality_types::VitalityComponent;
use cuii3d_math::stats;

/// Service providing simulation updates for entity vitality.
pub struct VitalityService;

impl VitalitySimulationService for VitalityService {
    /// Updates vitality state based on exertion and time.
    fn update_vitality(&self, vitality: &mut VitalityComponent, exertion_delta: f32, dt: f32) {
        let (new_ex, new_en, new_exh) = stats::simulate_vitality_step(
            vitality.exertion,
            vitality.energy,
            vitality.exhaustion,
            vitality.max_exertion,
            vitality.max_energy,
            exertion_delta,
            dt,
        );
        vitality.exertion = new_ex;
        vitality.energy = new_en;
        vitality.exhaustion = new_exh;
    }

    /// Updates vitality state considering thermal stress.
    fn update_vitality_with_thermal(&self, vitality: &mut VitalityComponent, thermal: &cuii3d_common::ThermalComponent, exertion_delta: f32, dt: f32) {
        // Calculate metabolic penalty based on temperature (L1 Math)
        let penalty = cuii3d_math::metabolism::calculate_thermal_metabolic_penalty(
            thermal.temperature,
            15.0, // Optimal Low (L2 would normally provide this)
            30.0, // Optimal High
            0.5,  // Penalty Scale
        );
        
        // Apply penalty to exertion
        let adjusted_exertion = exertion_delta * penalty;
        self.update_vitality(vitality, adjusted_exertion, dt);
    }

    /// Calculates the performance malus based on exhaustion (0.0 to 1.0).
    fn calculate_exhaustion_malus(&self, exhaustion: f32) -> f32 {
        // Linear malus: 0% exhaustion = 1.0x multiplier, 100% = 0.5x
        stats::calculate_exhaustion_malus(exhaustion)
    }
}
