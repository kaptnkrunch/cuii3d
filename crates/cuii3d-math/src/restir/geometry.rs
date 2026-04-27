//! Geometric primitives and intersection routines.

use crate::restir::vec::Vec3;
pub use crate::geometry::aabb::Aabb;
pub use crate::geometry::ray::Ray;

/// Triangle geometry with precomputed edges for fast intersection.

/// Triangle geometry with precomputed edges for fast intersection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    /// First vertex position.
    pub v0: Vec3,
    /// Second vertex position.
    pub v1: Vec3,
    /// Third vertex position.
    pub v2: Vec3,
    /// Precomputed edge vector from v0 to v1.
    pub e0: Vec3,
    /// Precomputed edge vector from v0 to v2.
    pub e1: Vec3,
    /// Precomputed normal (not necessarily normalized).
    pub normal: Vec3,
}

impl Triangle {
    /// Creates a triangle from three vertices.
    pub fn new(v0: Vec3, v1: Vec3, v2: Vec3) -> Self {
        let e0 = v1 - v0;
        let e1 = v2 - v0;
        let normal = e0.cross(e1);
        Self { v0, v1, v2, e0, e1, normal }
    }

    /// Returns the geometric normal (normalized).
    pub fn geometric_normal(&self) -> Vec3 {
        self.normal.normalize_or(Vec3::Y)
    }

    /// Computes the area of the triangle.
    pub fn area(&self) -> f32 {
        self.normal.length() * 0.5
    }

    /// Samples a point uniformly on the triangle surface.
    pub fn sample_uniform(&self, u: f32, v: f32) -> Vec3 {
        let sqrt_u = u.sqrt();
        let w = 1.0 - sqrt_u;
        let v = v * sqrt_u;
        self.v0 * (1.0 - w - v) + self.v1 * w + self.v2 * v
    }
}

/// Sphere geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    /// Center position.
    pub center: Vec3,
    /// Radius.
    pub radius: f32,
}

impl Sphere {
    /// Creates a new sphere.
    pub const fn new(center: Vec3, radius: f32) -> Self {
        Self { center, radius }
    }

    /// Returns the surface area.
    pub fn surface_area(&self) -> f32 {
        4.0 * std::f32::consts::PI * self.radius * self.radius
    }
}

/// Hit information from a ray-surface intersection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitInfo {
    /// Intersection point in world space.
    pub point: Vec3,
    /// Surface normal at the hit point (normalized, facing the ray).
    pub normal: Vec3,
    /// Parametric distance along the ray.
    pub t: f32,
    /// Barycentric coordinates (u, v) if hitting a triangle.
    pub barycentric: Option<(f32, f32)>,
    /// Index of the hit primitive.
    pub primitive_id: u32,
    /// Index of the hit instance.
    pub instance_id: u32,
}

