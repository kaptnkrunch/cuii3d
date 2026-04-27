//! Mathematical distributions for environmental effects.
//!
//! This module provides pure mathematical functions for distribution mapping,
//! boundary transitions, and linear interpolation.

use glam::Vec2;

/// Calculates the latitude-based periodic effect.
/// 
/// Formula: -30 * sin(lat) + 10
pub fn calculate_sine_offset(lat: f32) -> f32 {
    -30.0 * lat.sin() + 10.0
}

/// Calculates a normalized blend factor for boundary transitions.
pub fn calculate_linear_blend(value: f32, center: f32, width: f32) -> f32 {
    ((value - center) / width).abs()
}

/// Calculates a linear interpolation between two bounds based on a factor.
pub fn calculate_linear_interpolation(min_val: f32, max_val: f32, factor: f32) -> f32 {
    let normalized = factor / 100.0;
    min_val + (max_val - min_val) * normalized
}
