//! Sampling routines for Monte Carlo integration.
//!
//! Provides functions for sampling disks, hemispheres, and spheres
//! used in path tracing and ReSTIR candidate generation.

use crate::restir::vec::{Vec2, Vec3};
use rand::RngCore;

/// Samples a point uniformly on a unit disk using polar mapping.
///
/// # Arguments
///
/// * `u1`, `u2` - Uniform random numbers in `[0, 1)`.
pub fn sample_disk(u1: f32, u2: f32) -> Vec2 {
    let r = u1.sqrt();
    let theta = 2.0 * std::f32::consts::PI * u2;
    Vec2::new(r * theta.cos(), r * theta.sin())
}

/// Samples a direction on the unit hemisphere with cosine-weighted distribution.
///
/// PDF: `p(ω) = cos θ / π`
///
/// # Arguments
///
/// * `u1`, `u2` - Uniform random numbers in `[0, 1)`.
pub fn sample_hemisphere_cosine(u1: f32, u2: f32) -> Vec3 {
    let disk = sample_disk(u1, u2);
    let z = (1.0 - disk.x * disk.x - disk.y * disk.y).max(0.0).sqrt();
    Vec3::new(disk.x, disk.y, z)
}

/// Samples a direction uniformly on the unit hemisphere.
///
/// PDF: `p(ω) = 1 / (2π)`
pub fn sample_hemisphere_uniform(u1: f32, u2: f32) -> Vec3 {
    let z = u1;
    let r = (1.0 - z * z).max(0.0).sqrt();
    let phi = 2.0 * std::f32::consts::PI * u2;
    Vec3::new(r * phi.cos(), r * phi.sin(), z)
}

/// Samples a direction uniformly on the unit sphere.
///
/// PDF: `p(ω) = 1 / (4π)`
pub fn sample_sphere_uniform(u1: f32, u2: f32) -> Vec3 {
    let z = 1.0 - 2.0 * u1;
    let r = (1.0 - z * z).max(0.0).sqrt();
    let phi = 2.0 * std::f32::consts::PI * u2;
    Vec3::new(r * phi.cos(), r * phi.sin(), z)
}

/// A seeded random number generator for deterministic sampling.
///
/// Uses a simple xorshift-based generator suitable for GPU-like
/// parallel execution where each pixel has its own seed.
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    /// Creates a new seeded RNG.
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    /// Returns the next `f32` in `[0, 1)`.
    pub fn next_f32(&mut self) -> f32 {
        // Use upper 24 bits for float precision
        let bits = self.next_u32() >> 8;
        bits as f32 / 16_777_216.0
    }

    /// Returns a `Vec2` of random numbers in `[0, 1)`.
    pub fn next_vec2(&mut self) -> Vec2 {
        Vec2::new(self.next_f32(), self.next_f32())
    }

    /// Returns a `Vec3` of random numbers in `[0, 1)`.
    pub fn next_vec3(&mut self) -> Vec3 {
        Vec3::new(self.next_f32(), self.next_f32(), self.next_f32())
    }
}

impl rand::RngCore for SeededRng {
    fn next_u32(&mut self) -> u32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state >> 32) as u32
    }

    fn next_u64(&mut self) -> u64 {
        let hi = self.next_u32() as u64;
        let lo = self.next_u32() as u64;
        (hi << 32) | lo
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(4) {
            let val = self.next_u32();
            let bytes = val.to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }

    fn try_fill_bytes(&mut self, _dest: &mut [u8]) -> Result<(), rand::Error> {
        self.fill_bytes(_dest);
        Ok(())
    }
}
