//! Distance metrics for spatial and rotational states.

use glam::{Vec3, Quat};

/// Represents the spatial and motion state of an object.
#[derive(Debug, Clone, Copy)]
pub struct SpatialState {
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
}

/// Calculates the L2 distance between two spatial states.
///
/// This is used to measure divergence between different physics solvers (e.g., Analytical vs Neural).
pub fn calculate_spatial_l2_distance(s1: SpatialState, s2: SpatialState) -> f32 {
    let pos_dist = (s1.position - s2.position).length_squared();

    // Quaternion L2 distance in 4D space
    let q1 = s1.rotation.to_array();
    let q2 = s2.rotation.to_array();
    let rot_dist = (q1[0] - q2[0]).powi(2)
        + (q1[1] - q2[1]).powi(2)
        + (q1[2] - q2[2]).powi(2)
        + (q1[3] - q2[3]).powi(2);

    let lin_vel_dist = (s1.linear_velocity - s2.linear_velocity).length_squared();
    let ang_vel_dist = (s1.angular_velocity - s2.angular_velocity).length_squared();

    (pos_dist + rot_dist + lin_vel_dist + ang_vel_dist).sqrt()
}
