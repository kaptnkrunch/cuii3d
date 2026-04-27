//! Ray primitive for intersection tests.

use glam::Vec3;

/// A ray with origin, direction, and parametric bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Ray origin.
    pub origin: Vec3,
    /// Normalized ray direction.
    pub direction: Vec3,
    /// Minimum parametric distance (`t_min`).
    pub t_min: f32,
    /// Maximum parametric distance (`t_max`).
    pub t_max: f32,
}

impl Ray {
    /// Creates a new ray with default bounds `[1e-4, f32::INFINITY]`.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
            t_min: 1e-4,
            t_max: f32::INFINITY,
        }
    }

    /// Evaluates the ray at parameter `t`: `origin + t * direction`.
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }
}
