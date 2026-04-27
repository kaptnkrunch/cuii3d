//! Lattice AI mathematical primitives.

use crate::basic;

/// Computes thermal need delta based on environment temperature.
pub fn calculate_thermal_delta(temp: f32) -> f32 {
    if temp < 10.0 {
        -1.0
    } else if temp > 40.0 {
        -2.0
    } else {
        0.5
    }
}

/// Computes aggression need delta based on player proximity.
pub fn calculate_aggression_delta(player_within_range: bool) -> f32 {
    if player_within_range {
        2.0
    } else {
        -0.1
    }
}

/// Updates structural needs based on health and stability.
pub fn update_structural_needs(current: f32, delta: f32) -> f32 {
    (current + delta).clamp(0.0, 100.0)
}

/// Computes the replication need increment based on target aggression and current need.
pub fn calculate_replication_increment(target_aggression: f32, current_replication: f32) -> f32 {
    (target_aggression - current_replication) * 0.1
}
