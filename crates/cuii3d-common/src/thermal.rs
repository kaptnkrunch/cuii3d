//! Thermal types for the Fire-X simulation.
//!
//! This module defines the POD (Plain Old Data) types for thermal state and constants,
//! ensuring zero external dependencies in the L0 layer.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalComponent {
    /// Local temperature in Kelvin (K).
    pub temperature: f32,
    /// Mass fraction of combustible fuel (0.0 to 1.0).
    pub mass_fraction_fuel: f32,
    /// Mass fraction of oxidizer (e.g., Oxygen) (0.0 to 1.0).
    pub mass_fraction_oxidizer: f32,
    /// Specific heat capacity (J / (kg·K)).
    pub heat_capacity: f32,
}

impl Default for ThermalComponent {
    fn default() -> Self {
        Self {
            temperature: 293.15, // 20°C
            mass_fraction_fuel: 0.0,
            mass_fraction_oxidizer: 0.21, // Earth atmosphere
            heat_capacity: 1005.0, // Approx. air
        }
    }
}

/// Physical constants for thermal calculations.
pub struct ThermalConstants;

impl ThermalConstants {
    /// Stefan-Boltzmann constant (W / (m²·K⁴)).
    pub const SIGMA: f32 = 5.670374419e-8;
    
    /// Gas constant for air (J / (kg·K)).
    pub const R_AIR: f32 = 287.058;
    
    /// Standard atmospheric pressure at sea level (Pa).
    pub const P_ATM: f32 = 101325.0;
}
