//! Vector and matrix types built on `glam`.
//!
//! We re-export and extend glam types with ReSTIR-specific operations
//! such as safe normalization and finite checks.

pub use glam::{Vec2, Vec3, Vec4, Mat3, Mat4, Quat};

/// Extension trait for vector safety and utility operations.
pub trait VecExt {
    /// Returns a normalized vector, or a fallback if the length is near zero.
    fn normalize_or(self, fallback: Self) -> Self;
    /// Returns true if all components are finite (not NaN or Inf).
    fn is_finite(&self) -> bool;
    /// Clamps each component to `[min, max]`.
    fn clamp(self, min: f32, max: f32) -> Self;
}

impl VecExt for Vec3 {
    fn normalize_or(self, fallback: Vec3) -> Vec3 {
        let len_sq = self.length_squared();
        if len_sq > 1e-12 {
            self / len_sq.sqrt()
        } else {
            fallback
        }
    }

    fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    fn clamp(self, min: f32, max: f32) -> Vec3 {
        Vec3::new(
            self.x.clamp(min, max),
            self.y.clamp(min, max),
            self.z.clamp(min, max),
        )
    }
}

impl VecExt for Vec2 {
    fn normalize_or(self, fallback: Vec2) -> Vec2 {
        let len_sq = self.length_squared();
        if len_sq > 1e-12 {
            self / len_sq.sqrt()
        } else {
            fallback
        }
    }

    fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    fn clamp(self, min: f32, max: f32) -> Vec2 {
        Vec2::new(self.x.clamp(min, max), self.y.clamp(min, max))
    }
}
