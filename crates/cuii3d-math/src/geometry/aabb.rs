//! Axis-Aligned Bounding Box (AABB) utility.

use glam::Vec3;

/// Axis-Aligned Bounding Box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Create an AABB from min/max corner points.
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    /// Create an AABB from a centre point and half-extents.
    pub fn from_center(center: Vec3, half_extents: Vec3) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    /// Creates an empty Aabb with infinite bounds.
    pub fn empty() -> Self {
        Self {
            min: Vec3::splat(f32::MAX),
            max: Vec3::splat(f32::MIN),
        }
    }

    /// Expands the Aabb to include the given point.
    pub fn expand(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    /// Centre of the AABB.
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// Positive half-extents (always ≥ 0).
    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    /// Returns true if the Aabb potentially overlaps a sphere with center `c` and radius `r`.
    pub fn overlaps_sphere(&self, c: Vec3, r: f32) -> bool {
        let closest = c.clamp(self.min, self.max);
        let dist_sq = (c - closest).length_squared();
        dist_sq <= r * r
    }

    /// Compute surface area of the AABB.
    pub fn surface_area(&self) -> f32 {
        let d = self.max - self.min;
        2.0 * (d.x * d.y + d.x * d.z + d.y * d.z)
    }

    /// The positive vertex (farthest in a given normal direction).
    pub fn positive_vertex(&self, normal: Vec3) -> Vec3 {
        Vec3::new(
            if normal.x >= 0.0 { self.max.x } else { self.min.x },
            if normal.y >= 0.0 { self.max.y } else { self.min.y },
            if normal.z >= 0.0 { self.max.z } else { self.min.z },
        )
    }

    /// The negative vertex (farthest against a given normal direction).
    pub fn negative_vertex(&self, normal: Vec3) -> Vec3 {
        Vec3::new(
            if normal.x >= 0.0 { self.min.x } else { self.max.x },
            if normal.y >= 0.0 { self.min.y } else { self.max.y },
            if normal.z >= 0.0 { self.min.z } else { self.max.z },
        )
    }

    /// Returns true if the ray intersects this AABB.
    pub fn intersect_ray(&self, ray: &crate::geometry::ray::Ray) -> bool {
        let mut tmin = ray.t_min;
        let mut tmax = ray.t_max;

        for i in 0..3 {
            let inv_d = 1.0 / ray.direction[i];
            let t1 = (self.min[i] - ray.origin[i]) * inv_d;
            let t2 = (self.max[i] - ray.origin[i]) * inv_d;
            let tnear = t1.min(t2);
            let tfar = t1.max(t2);
            tmin = tmin.max(tnear);
            tmax = tmax.min(tfar);
            if tmin > tmax {
                return false;
            }
        }
        true
    }
}
