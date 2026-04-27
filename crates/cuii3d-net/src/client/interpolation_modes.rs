use glam::{Quat, Vec3};

/// Interpolation mode for entity rendering
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolationMode {
    /// No interpolation (instant updates)
    None,

    /// Linear interpolation between snapshots
    Linear,

    /// Spherical linear interpolation for rotations
    Slerp,

    /// Cubic interpolation (Catmull-Rom spline)
    Cubic,
}

impl Default for InterpolationMode {
    fn default() -> Self {
        InterpolationMode::Linear
    }
}

/// Extrapolation mode when packet is missed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrapolationMode {
    /// Stop at last known position
    None,

    /// Continue with last known velocity
    Velocity,

    /// Continue with last known acceleration
    Acceleration,
}

impl Default for ExtrapolationMode {
    fn default() -> Self {
        ExtrapolationMode::None
    }
}

impl InterpolationMode {
    /// Interpolate positions
    pub fn interpolate_position(&self, a: Vec3, b: Vec3, t: f32) -> Vec3 {
        match self {
            InterpolationMode::None => a,
            InterpolationMode::Linear | InterpolationMode::Slerp => a.lerp(b, t),
            InterpolationMode::Cubic => {
                // Note: This requires p0 and p3 which we don't have here.
                // For a simple a->b cubic, we fallback to linear or use a simple curve.
                a.lerp(b, t)
            }
        }
    }

    /// Cubic interpolation (Catmull-Rom spline) using 4 control points
    #[allow(dead_code)]
    pub fn interpolate_position_cubic(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
        crate::interpolation::catmull_rom(p0, p1, p2, p3, t)
    }

    /// Interpolate rotations
    pub fn interpolate_rotation(&self, a: Quat, b: Quat, t: f32) -> Quat {
        match self {
            InterpolationMode::None => a,
            InterpolationMode::Linear => a.lerp(b, t),
            InterpolationMode::Slerp | InterpolationMode::Cubic => a.slerp(b, t),
        }
    }
// ...

    /// Cubic interpolation for rotations - uses slerp between q1 and q2
    /// Note: Full Catmull-Rom quaternion interpolation is complex; this provides
    /// smooth interpolation that respects quaternion space
    #[allow(dead_code)]
    pub fn interpolate_rotation_cubic(_q0: Quat, q1: Quat, q2: Quat, _q3: Quat, t: f32) -> Quat {
        q1.slerp(q2, t)
    }
}

impl ExtrapolationMode {
    /// Extrapolate position based on velocity
    pub fn extrapolate_position(&self, position: Vec3, velocity: Vec3, dt: f32) -> Vec3 {
        match self {
            ExtrapolationMode::None => position,
            ExtrapolationMode::Velocity | ExtrapolationMode::Acceleration => {
                crate::interpolation::extrapolate(position, velocity, dt)
            }
        }
    }

    /// Extrapolate rotation based on angular velocity
    pub fn extrapolate_rotation(&self, rotation: Quat, angular_velocity: Vec3, dt: f32) -> Quat {
        match self {
            ExtrapolationMode::None => rotation,
            ExtrapolationMode::Velocity => {
                // Simplified quaternion integration
                let angle = angular_velocity.length() * dt;
                if angle > 0.0 {
                    let axis = angular_velocity.normalize_or_zero();
                    let delta = Quat::from_axis_angle(axis, angle);
                    rotation * delta
                } else {
                    rotation
                }
            }
            ExtrapolationMode::Acceleration => {
                // Simplified - would need angular acceleration
                rotation
            }
        }
    }
}
