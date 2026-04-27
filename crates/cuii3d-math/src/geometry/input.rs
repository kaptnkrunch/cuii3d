//! Geometry types for camera and input.

use glam::Vec3;

/// First-person camera input
#[derive(Debug, Clone, Copy)]
pub struct FpInput {
    pub move_delta: Vec3,
    pub look_delta: Vec3,
    pub sprint: bool,
}

impl Default for FpInput {
    fn default() -> Self {
        Self {
            move_delta: Vec3::ZERO,
            look_delta: Vec3::ZERO,
            sprint: false,
        }
    }
}

/// Orbit camera input
#[derive(Debug, Clone, Copy)]
pub struct OrbitInput {
    pub rotate_delta: Vec3,
    pub zoom_delta: f32,
    pub pan_delta: Vec3,
}

impl Default for OrbitInput {
    fn default() -> Self {
        Self {
            rotate_delta: Vec3::ZERO,
            zoom_delta: 0.0,
            pan_delta: Vec3::ZERO,
        }
    }
}