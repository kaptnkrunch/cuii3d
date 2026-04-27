//! Mathematical utilities for combustion and thermal dynamics.
//!
//! This module implements the core mathematical solvers for combustion and heat transfer,
//! adhering to the L1 Pure Math Law (no domain-specific keywords).

use std::f32::consts::PI;

/// Implements the Arrhenius equation for calculating reaction rates.
///
/// $k = A \cdot \exp(-E_a / (R \cdot T))$
///
/// # Arguments
/// * `pre_exponential` - The pre-exponential factor (A)
/// * `activation_energy` - The activation energy (Ea)
/// * `gas_constant` - The universal gas constant (R)
/// * `temperature` - Absolute temperature in Kelvin (T)
pub fn arrhenius_rate(pre_exponential: f32, activation_energy: f32, gas_constant: f32, temperature: f32) -> f32 {
    if temperature <= 0.0 {
        return 0.0;
    }
    pre_exponential * (-(activation_energy / (gas_constant * temperature))).exp()
}

/// Calculates heat transfer due to conduction.
///
/// $q = -k \cdot (T_2 - T_1) / \Delta x$
pub fn conduction_flux(conductivity: f32, temp_diff: f32, distance: f32) -> f32 {
    if distance <= 0.0 {
        return 0.0;
    }
    -conductivity * (temp_diff / distance)
}

/// Calculates heat transfer due to convection.
///
/// $q = h \cdot (T_s - T_\infty)$
pub fn convection_flux(coeff: f32, temp_surface: f32, temp_ambient: f32) -> f32 {
    coeff * (temp_surface - temp_ambient)
}

/// Calculates heat transfer due to radiation (Stefan-Boltzmann law).
///
/// $q = \epsilon \cdot \sigma \cdot (T_s^4 - T_\infty^4)$
pub fn radiation_flux(emissivity: f32, sigma: f32, temp_surface: f32, temp_ambient: f32) -> f32 {
    let ts4 = temp_surface.powi(4);
    let ta4 = temp_ambient.powi(4);
    emissivity * sigma * (ts4 - ta4)
}

/// Calculates the heat release rate for a chemical reaction.
pub fn heat_release_rate(reaction_rate: f32, mass_fraction: f32, heat_of_combustion: f32) -> f32 {
    reaction_rate * mass_fraction * heat_of_combustion
}

/// Calculates the radiative heat flux from a point source.
///
/// Formula: q = (epsilon * sigma * T^4) / (4 * pi * r^2)
pub fn calculate_radiative_flux(
    temperature: f32,
    distance_sq: f32,
    epsilon: f32,
    sigma: f32,
) -> f32 {
    (epsilon * sigma * temperature.powi(4)) / (4.0 * PI * distance_sq)
}

/// Calculates the temperature decay towards an ambient value.
///
/// Formula: T(t) = T_ambient + (T_initial - T_ambient) * exp(-cooling_rate * t)
pub fn exponential_temperature_decay(
    initial_temp: f32,
    ambient_temp: f32,
    cooling_rate: f32,
    dt: f32,
) -> f32 {
    ambient_temp + (initial_temp - ambient_temp) * (-cooling_rate * dt).exp()
}

/// Calculates the buoyancy force magnitude based on temperature difference.
pub fn calculate_buoyancy(temp: f32, ambient_temp: f32, magnitude: f32) -> f32 {
    (temp - ambient_temp) * magnitude
}

/// Calculates the source position for advection.
pub fn calculate_advection_source(pos: f32, vel: f32, dt: f32, cell_size: f32) -> f32 {
    pos - (vel * dt / cell_size)
}

/// Calculates the ignition temperature based on distance from center.
pub fn calculate_ignition_temperature(temperature: f32, dist: f32, radius: f32) -> f32 {
    temperature * (1.0 - dist / radius)
}

/// Computes the 1D index for a 3D grid.
pub fn calculate_grid_index(x: u32, y: u32, z: u32, grid_size: [usize; 3]) -> usize {
    (x as usize * grid_size[1] * grid_size[2]) + (y as usize * grid_size[2]) + z as usize
}
