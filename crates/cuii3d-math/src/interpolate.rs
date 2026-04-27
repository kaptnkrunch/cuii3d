//! Pure interpolation mathematics.

use glam::{Quat, Vec3};

/// Interpolation mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpMode {
    None,
    Linear,
    Smoothstep,
    Cubic,
}

/// Linear interpolation for f32
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Linear interpolation for Vec3
pub fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Vec3::new(lerp(a.x, b.x, t), lerp(a.y, b.y, t), lerp(a.z, b.z, t))
}

/// Linear interpolation for Quat (slerp-like but simpler)
pub fn lerp_quat(a: Quat, b: Quat, t: f32) -> Quat {
    let dot = a.dot(b);
    let b = if dot < 0.0 { -b } else { b };
    Quat::from_xyzw(
        lerp(a.w, b.w, t),
        lerp(a.x, b.x, t),
        lerp(a.y, b.y, t),
        lerp(a.z, b.z, t),
    )
    .normalize()
}

/// Raw smoothstep polynomial
pub fn smoothstep_poly(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Smoothstep interpolation (ease in-out)
pub fn smoothstep(a: f32, b: f32, t: f32) -> f32 {
    let t = ((t - a) / (b - a)).clamp(0.0, 1.0);
    smoothstep_poly(t)
}

/// Cubic interpolation (smooth acceleration)
pub fn cubic(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let t2 = t * t;
    let t3 = t2 * t;
    (2.0 * t3 - 3.0 * t2 + 1.0) * a + (t3 - 2.0 * t2 + t) * b
}

/// Linear extrapolation for dead reckoning (no acceleration)
pub fn extrapolate(current: Vec3, velocity: Vec3, dt: f32) -> Vec3 {
    current + velocity * dt
}

/// Quadratic extrapolation for dead reckoning with acceleration.
pub fn extrapolate_accelerated(current: Vec3, velocity: Vec3, acceleration: Vec3, dt: f32) -> Vec3 {
    current + velocity * dt + acceleration * (0.5 * dt * dt)
}

/// Catmull-Rom spline for smooth paths
pub fn catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;

    Vec3::new(
        0.5 * ((2.0 * p1.x)
            + (-p0.x + p2.x) * t
            + (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t2
            + (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t3),
        0.5 * ((2.0 * p1.y)
            + (-p0.y + p2.y) * t
            + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2
            + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3),
        0.5 * ((2.0 * p1.z)
            + (-p0.z + p2.z) * t
            + (2.0 * p0.z - 5.0 * p1.z + 4.0 * p2.z - p3.z) * t2
            + (-p0.z + 3.0 * p1.z - 3.0 * p2.z + p3.z) * t3),
    )
}
