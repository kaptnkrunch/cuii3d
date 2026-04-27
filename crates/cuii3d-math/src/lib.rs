#![allow(warnings)]
//! Math utilities module - quantization, interpolation, fractal, and morphable terrain

pub mod ai_math;
pub mod basic;
pub mod complex;
pub mod distributions;
pub mod elliptic;
pub mod fractal;
pub mod generative;
pub mod geometry;
pub mod interpolate;
pub mod interpolation;
pub mod lattice;
pub mod metabolism;
pub mod noise;
pub mod physics;
pub mod quantize;
pub mod random;
pub mod render_math;
pub mod sdf;
pub mod spatial;
pub mod stats;
pub mod terrain_math;
pub mod time;
pub mod voxel_grid;
pub mod restir;


pub use stats::*;
pub use geometry::rotate_y;
pub use physics::combustion::{calculate_radiative_flux, arrhenius_rate, exponential_temperature_decay};
pub use basic::Vec4;
pub use complex::Complex;
pub use elliptic::{sn, cn, dn, elliptic_k};
pub use voxel_grid::VoxelGrid;
