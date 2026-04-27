//! Quantization utilities for network delta compression

use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Quantized position using 16-bit coordinates
/// Range: -327.68 to 327.67 meters with 0.01m precision
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizedPosition {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}

impl QuantizedPosition {
    const SCALE: f32 = 100.0; // 0.01m per unit

    pub fn from_vec3(pos: Vec3) -> Self {
        QuantizedPosition {
            x: (pos.x * Self::SCALE).clamp(-327.68, 327.67) as i16,
            y: (pos.y * Self::SCALE).clamp(-327.68, 327.67) as i16,
            z: (pos.z * Self::SCALE).clamp(-327.68, 327.67) as i16,
        }
    }

    pub fn to_vec3(self) -> Vec3 {
        Vec3::new(
            self.x as f32 / Self::SCALE,
            self.y as f32 / Self::SCALE,
            self.z as f32 / Self::SCALE,
        )
    }
}

/// Quantized rotation using 16-bit quaternion
/// Reduced precision but sufficient for networking
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizedRotation {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub w: i16,
}

impl QuantizedRotation {
    const PRECISION: f32 = 32767.0;

    pub fn from_quat(rot: Quat) -> Self {
        QuantizedRotation {
            x: (rot.x * Self::PRECISION) as i16,
            y: (rot.y * Self::PRECISION) as i16,
            z: (rot.z * Self::PRECISION) as i16,
            w: (rot.w * Self::PRECISION) as i16,
        }
    }

    pub fn to_quat(self) -> Quat {
        Quat::from_xyzw(
            self.x as f32 / Self::PRECISION,
            self.y as f32 / Self::PRECISION,
            self.z as f32 / Self::PRECISION,
            self.w as f32 / Self::PRECISION,
        )
        .normalize()
    }
}

/// Quantized scale using 8-bit per component
/// Range: 0.0 to 25.5 with 0.1 precision
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizedScale {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

impl QuantizedScale {
    const SCALE: f32 = 10.0; // 0.1 per unit

    pub fn from_vec3(scale: Vec3) -> Self {
        QuantizedScale {
            x: (scale.x * Self::SCALE).clamp(0.0, 255.0) as u8,
            y: (scale.y * Self::SCALE).clamp(0.0, 255.0) as u8,
            z: (scale.z * Self::SCALE).clamp(0.0, 255.0) as u8,
        }
    }

    pub fn to_vec3(self) -> Vec3 {
        Vec3::new(
            self.x as f32 / Self::SCALE,
            self.y as f32 / Self::SCALE,
            self.z as f32 / Self::SCALE,
        )
    }
}

/// Full quantized transform - 7 bytes total
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizedTransform {
    pub position: QuantizedPosition,
    pub rotation: QuantizedRotation,
    pub scale: QuantizedScale,
}

impl QuantizedTransform {
    pub fn from_components(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        QuantizedTransform {
            position: QuantizedPosition::from_vec3(position),
            rotation: QuantizedRotation::from_quat(rotation),
            scale: QuantizedScale::from_vec3(scale),
        }
    }

    pub fn to_components(self) -> (Vec3, Quat, Vec3) {
        (
            self.position.to_vec3(),
            self.rotation.to_quat(),
            self.scale.to_vec3(),
        )
    }
}

impl From<QuantizedTransform> for cuii3d_common::Transform {
    fn from(qt: QuantizedTransform) -> Self {
        let (pos, rot, scale) = qt.to_components();
        cuii3d_common::Transform {
            position: pos.into(),
            rotation: rot.into(),
            scale: scale.into(),
        }
    }
}

/// Velocity quantization - for physics state updates
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizedVelocity {
    pub linear: QuantizedPosition,
    pub angular: QuantizedPosition,
}

impl QuantizedVelocity {
    pub fn from_velocities(linear: Vec3, angular: Vec3) -> Self {
        QuantizedVelocity {
            linear: QuantizedPosition::from_vec3(linear),
            angular: QuantizedPosition::from_vec3(angular),
        }
    }

    pub fn to_velocities(self) -> (Vec3, Vec3) {
        (self.linear.to_vec3(), self.angular.to_vec3())
    }
}

impl From<QuantizedVelocity> for cuii3d_common::Velocity {
    fn from(qv: QuantizedVelocity) -> Self {
        let (linear, angular) = qv.to_velocities();
        cuii3d_common::Velocity {
            linear: linear.into(),
            angular: angular.into(),
        }
    }
}
