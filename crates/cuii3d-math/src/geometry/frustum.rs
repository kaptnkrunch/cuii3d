// Rust guideline compliant 2026-02-21

//! View frustum — CPU-side culling plane extraction and AABB tests.
//!
//! Extract a [`Frustum`] from any combined view-projection matrix and use it
//! to cull objects before submitting draw calls.
//!
//! # Example
//! ```rust
//! use cuii3d_camera::frustum::{Frustum, Aabb};
//! use glam::{Mat4, Vec3};
//!
//! let vp = Mat4::perspective_rh(60_f32.to_radians(), 16.0/9.0, 0.1, 500.0)
//!          * Mat4::look_at_rh(Vec3::new(0.0, 5.0, 10.0), Vec3::ZERO, Vec3::Y);
//! let frustum = Frustum::from_view_projection(vp);
//! let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
//! assert!(frustum.intersects_aabb(&aabb));
//! ```

use glam::{Vec3, Vec4};
use crate::geometry::aabb::Aabb;

// ── Plane ─────────────────────────────────────────────────────────────────────

/// A half-space plane stored as a normalised `(normal, distance)` pair.
///
/// Points on the positive side satisfy `normal · p + distance >= 0`.
#[derive(Debug, Clone, Copy)]
pub struct Plane {
    /// Normalised plane normal.
    normal: Vec3,
    /// Signed distance from origin.
    distance: f32,
}

impl Plane {
    /// Construct from a raw `Vec4` coefficient `(a, b, c, d)` where
    /// `ax + by + cz + d = 0`. Normalises the normal vector.
    fn from_vec4(v: Vec4) -> Self {
        let len = Vec3::new(v.x, v.y, v.z).length();
        let inv = if len > f32::EPSILON { 1.0 / len } else { 1.0 };
        Self {
            normal: Vec3::new(v.x * inv, v.y * inv, v.z * inv),
            distance: v.w * inv,
        }
    }

    /// Signed distance from a point to this plane.
    ///
    /// Positive means the point is on the front side.
    pub fn signed_distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.distance
    }
}

// ── Frustum ───────────────────────────────────────────────────────────────────

// ── Frustum ───────────────────────────────────────────────────────────────────

/// Six-plane view frustum extracted from a combined view-projection matrix.
///
/// Plane ordering: `[Left, Right, Bottom, Top, Near, Far]`.
#[derive(Debug, Clone, Copy)]
pub struct Frustum {
    /// Six frustum planes in view-projection space.
    ///
    /// Indexed as: 0=Left, 1=Right, 2=Bottom, 3=Top, 4=Near, 5=Far.
    pub planes: [Plane; 6],
}

impl Frustum {
    /// Extract frustum planes from a combined view-projection matrix.
    ///
    /// Uses Gribb–Hartmann plane extraction for the 6 clip planes.
    /// The resulting planes are inward-facing (positive side = inside).
    pub fn from_view_projection(vp: glam::Mat4) -> Self {
        let m = vp.to_cols_array_2d();
        // Each column is [x, y, z, w] of the matrix column.
        // Row-major extraction per Gribb–Hartmann:
        let col = |c: usize| Vec4::new(m[c][0], m[c][1], m[c][2], m[c][3]);

        // Build row vectors from transposed columns.
        let r0 = Vec4::new(m[0][0], m[1][0], m[2][0], m[3][0]);
        let r1 = Vec4::new(m[0][1], m[1][1], m[2][1], m[3][1]);
        let r2 = Vec4::new(m[0][2], m[1][2], m[2][2], m[3][2]);
        let r3 = Vec4::new(m[0][3], m[1][3], m[2][3], m[3][3]);

        let planes = [
            Plane::from_vec4(r3 + r0), // Left
            Plane::from_vec4(r3 - r0), // Right
            Plane::from_vec4(r3 + r1), // Bottom
            Plane::from_vec4(r3 - r1), // Top
            Plane::from_vec4(r3 + r2), // Near
            Plane::from_vec4(r3 - r2), // Far
        ];

        // Suppress unused import; we read via row reconstruction above.
        let _ = col;

        Self { planes }
    }

    /// Returns `true` if the AABB is fully outside the frustum (should be culled).
    pub fn cull_aabb(&self, aabb: &Aabb) -> bool {
        for plane in &self.planes {
            if plane.signed_distance(aabb.positive_vertex(plane.normal)) < 0.0 {
                return true; // fully outside this plane
            }
        }
        false
    }

    /// Returns `true` if the AABB intersects or is inside the frustum.
    pub fn intersects_aabb(&self, aabb: &Aabb) -> bool {
        !self.cull_aabb(aabb)
    }

    /// Returns `true` if a sphere is at least partially inside the frustum.
    pub fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        for plane in &self.planes {
            if plane.signed_distance(center) < -radius {
                return false;
            }
        }
        true
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;

    fn test_frustum() -> Frustum {
        let proj = Mat4::perspective_rh(60_f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
        let view = Mat4::look_at_rh(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, Vec3::Y);
        Frustum::from_view_projection(proj * view)
    }

    #[test]
    fn aabb_at_origin_visible() {
        let frustum = test_frustum();
        let aabb = Aabb::new(Vec3::splat(-0.5), Vec3::splat(0.5));
        assert!(
            frustum.intersects_aabb(&aabb),
            "origin AABB must be visible"
        );
    }

    #[test]
    fn aabb_far_behind_camera_culled() {
        let frustum = test_frustum();
        // Camera at Z=10 looking at origin; behind camera is Z > 10.
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, 500.0), Vec3::new(1.0, 1.0, 502.0));
        assert!(frustum.cull_aabb(&aabb), "far-behind AABB must be culled");
    }

    #[test]
    fn sphere_at_origin_visible() {
        let frustum = test_frustum();
        assert!(frustum.intersects_sphere(Vec3::ZERO, 1.0));
    }

    #[test]
    fn aabb_center_and_half_extents_consistent() {
        let aabb = Aabb::new(Vec3::new(-2.0, -1.0, -3.0), Vec3::new(2.0, 1.0, 3.0));
        assert!((aabb.center() - Vec3::ZERO).length() < 1e-5);
        let he = aabb.half_extents();
        assert!((he.x - 2.0).abs() < 1e-5);
    }
}
