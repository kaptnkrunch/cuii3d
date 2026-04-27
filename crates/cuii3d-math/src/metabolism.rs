//! Metabolism and exertion math.
//!
//! This module provides the pure mathematical functions for calculating
//! energy consumption, recovery, and metabolic penalties.

/// Calculates the energy consumption rate based on exertion and basal metabolic rate.
///
/// # Arguments
/// * `bmr` - Basal Metabolic Rate (energy per second at rest)
/// * `exertion_factor` - Current activity level (1.0 = rest, >1.0 = active)
/// * `efficiency` - Metabolic efficiency (0.0 to 1.0)
pub fn calculate_metabolic_drain(bmr: f32, exertion_factor: f32, efficiency: f32) -> f32 {
    (bmr * exertion_factor) / efficiency.max(0.01)
}

/// Calculates the energy recovery rate based on current energy levels.
///
/// # Arguments
/// * `max_energy` - Maximum energy capacity
/// * `current_energy` - Current energy level
/// * `base_recovery` - Base recovery rate per second
pub fn calculate_recovery_rate(max_energy: f32, current_energy: f32, base_recovery: f32) -> f32 {
    let saturation = current_energy / max_energy;
    // Recovery slows down as energy approaches maximum
    base_recovery * (1.0 - saturation).max(0.0)
}

/// Calculates a metabolic penalty based on temperature deviation from optimal.
///
/// # Arguments
/// * `current_temp` - Current body temperature
/// * `opt_low` - Lower bound of optimal temperature range
/// * `opt_high` - Upper bound of optimal temperature range
/// * `penalty_scale` - Scaling factor for the penalty
pub fn calculate_thermal_metabolic_penalty(current_temp: f32, opt_low: f32, opt_high: f32, penalty_scale: f32) -> f32 {
    if current_temp >= opt_low && current_temp <= opt_high {
        return 1.0; // No penalty
    }
    
    let deviation = if current_temp < opt_low {
        opt_low - current_temp
    } else {
        current_temp - opt_high
    };
    
    // Exponential penalty for extreme temperatures
    1.0 + penalty_scale * (deviation * 0.1).exp()
}
