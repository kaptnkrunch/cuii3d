//! Vector utilities.

use glam::Vec3;

#[inline]
pub fn is_near(current: Vec3, target: Vec3, threshold: f32) -> bool {
    current.distance(target) < threshold
}

#[inline]
pub fn flee(pos: Vec3, target: Vec3) -> Vec3 {
    (pos - target).normalize()
}

#[inline]
pub fn integrate_pos(pos: Vec3, vel: Vec3, dt: f32) -> Vec3 {
    crate::interpolate::extrapolate(pos, vel, dt)
}
