//! Coordinate frame and transformation utilities.

use crate::restir::vec::{Vec3, Mat4};

/// A local shading frame (orthonormal basis) at a surface point.
///
/// Used to transform between world space and local tangent space
/// for BSDF evaluation and sampling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TangentFrame {
    /// Tangent vector (X axis in local space).
    pub tangent: Vec3,
    /// Bitangent vector (Y axis in local space).
    pub bitangent: Vec3,
    /// Normal vector (Z axis in local space).
    pub normal: Vec3,
}

impl TangentFrame {
    /// Creates a frame from a normal, computing tangent/bitangent.
    pub fn from_normal(normal: Vec3) -> Self {
        let n = normal.normalize_or(Vec3::Z);
        // Use Gram-Schmidt to find a perpendicular vector
        let t = if n.x.abs() > n.y.abs() {
            Vec3::new(-n.z, 0.0, n.x).normalize_or(Vec3::X)
        } else {
            Vec3::new(0.0, -n.z, n.y).normalize_or(Vec3::Y)
        };
        let b = n.cross(t).normalize_or(Vec3::Y);
        // Re-orthogonalize
        let t = b.cross(n);
        Self { tangent: t, bitangent: b, normal: n }
    }

    /// Transforms a vector from local frame to world space.
    pub fn local_to_world(&self, v: Vec3) -> Vec3 {
        self.tangent * v.x + self.bitangent * v.y + self.normal * v.z
    }

    /// Transforms a vector from world space to local frame.
    pub fn world_to_local(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            v.dot(self.tangent),
            v.dot(self.bitangent),
            v.dot(self.normal),
        )
    }
}

/// An affine transform combining rotation, scale, and translation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// The transformation matrix.
    pub matrix: Mat4,
    /// The inverse transformation matrix.
    pub inverse: Mat4,
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}

impl Transform {
    /// Creates a transform from a matrix, computing the inverse.
    pub fn new(matrix: Mat4) -> Self {
        Self {
            matrix,
            inverse: matrix.inverse(),
        }
    }

    /// Returns the identity transform.
    pub fn identity() -> Self {
        Self::new(Mat4::IDENTITY)
    }

    /// Transforms a point (applies translation).
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let v4 = self.matrix * p.extend(1.0);
        Vec3::new(v4.x, v4.y, v4.z) / v4.w
    }

    /// Transforms a direction (ignores translation).
    pub fn transform_vector(&self, v: Vec3) -> Vec3 {
        let v4 = self.matrix * v.extend(0.0);
        Vec3::new(v4.x, v4.y, v4.z)
    }
}
