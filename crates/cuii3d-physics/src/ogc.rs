//! OGC (Offset Volume for Collision) integration.
use glam::Vec3;

pub struct OffsetVolume {
    pub center: Vec3,
    pub half_extents: Vec3,
    pub radius: f32,
}

impl OffsetVolume {
    pub fn new(center: Vec3, half_extents: Vec3) -> Self {
        Self { center, half_extents, radius: half_extents.x.max(half_extents.y).max(half_extents.z) }
    }
}

pub fn calculate_penetration_depth(point: Vec3, surface_point: Vec3, normal: Vec3, radius: f32) -> f32 {
    (point - surface_point).dot(normal).max(0.0).min(radius)
}