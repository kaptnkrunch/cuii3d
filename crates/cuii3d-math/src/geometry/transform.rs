//! Coordinate transformations and projections.

use glam::Vec3;

/// Converts an equirectangular coordinate to a cubemap face sample direction.
pub fn equirectangular_to_cubemap_dir(
    direction: Vec3,
    right: Vec3,
    up: Vec3,
    u: f32,
    v: f32,
) -> Vec3 {
    (direction + right * u + up * v).normalize()
}

/// Converts a 3D sample direction to equirectangular UV coordinates.
pub fn sample_dir_to_equirectangular(sample_dir: Vec3) -> (f32, f32) {
    let mut u = sample_dir.z.atan2(sample_dir.x) / std::f32::consts::PI;
    let mut v = 1.0 - sample_dir.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;

    u = u * 0.5 + 0.5;
    v = v.clamp(0.0, 1.0);

    (u, v)
}

/// Rotates a vector around the Y axis.
pub fn rotate_y(v: Vec3, angle: f32) -> Vec3 {
    let cos = angle.cos();
    let sin = angle.sin();
    Vec3::new(v.x * cos + v.z * sin, v.y, -v.x * sin + v.z * cos)
}
